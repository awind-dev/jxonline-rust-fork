//! Audio playback (BGM + UI/action SFX) decoded with pure-Rust `symphonia`
//! and output via runtime `dlopen` (CoreAudio AudioQueue on macOS, PulseAudio/ALSA on Linux,
//! WinMM waveOut on Windows).

use std::collections::HashMap;
#[cfg(not(target_os = "macos"))]
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::io::{Cursor, ErrorKind};
use std::sync::mpsc::{channel, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
#[cfg(not(target_os = "macos"))]
use libloading::Library;
use symphonia::core::audio::{AudioBufferRef, SampleBuffer};
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::files::{key, Files};
use crate::npcres::{NpcAction, PlayerAction};
use crate::ui::parse_ini;

const OUT_RATE: u32 = 44_100;
const CHUNK_FRAMES: usize = 1024;
const MAX_ACTIVE_VOICES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiSound {
    WndOpenClose = 0,
    PopupOutgameWnd = 1,
    OverOutgameBtn = 2,
    PickPutItem = 3,
    PlayerAttrib = 4,
    FriendOnline = 5,
    ChatMsg = 6,
    SysMsg = 7,
}

impl UiSound {
    fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Self::WndOpenClose),
            1 => Some(Self::PopupOutgameWnd),
            2 => Some(Self::OverOutgameBtn),
            3 => Some(Self::PickPutItem),
            4 => Some(Self::PlayerAttrib),
            5 => Some(Self::FriendOnline),
            6 => Some(Self::ChatMsg),
            7 => Some(Self::SysMsg),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameSound {
    LevelUp = 9,
    LearnSkill = 10,
    UseItem = 13,
}

#[derive(Default)]
pub struct AudioTables {
    pub title_music: Vec<String>,
    pub map_music: HashMap<i32, (String, f32)>,
    pub ui_sounds: HashMap<UiSound, String>,
    pub game_sounds: HashMap<GameSound, String>,
    pub player_sounds: HashMap<PlayerAction, String>,
    pub npc_sounds: HashMap<(String, NpcAction), String>,
}

fn normalize_sound_path(raw: &str) -> Option<String> {
    let s = raw.trim().replace('/', "\\");
    let s = s.trim_start_matches('\\');
    if s.is_empty() {
        return None;
    }
    if s.len() >= 6 && s[..6].eq_ignore_ascii_case("sound\\") {
        Some(format!("\\{s}"))
    } else {
        Some(format!("\\Sound\\{s}"))
    }
}

impl AudioTables {
    pub fn load(files: &Files) -> Self {
        let mut out = Self::default();

        if let Some(txt) = files.text("ui/杂烩.ini") {
            let sections = parse_ini(&txt);
            if let Some(sec) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("JustLaunched")) {
                let count = sec.num("TitleMusicCount").unwrap_or(0.0).max(0.0) as usize;
                for i in 0..count {
                    if let Some(path) = sec.str(&format!("TitleMusic_{i}")).map(str::trim).filter(|s| !s.is_empty()) {
                        out.title_music.push(path.to_string());
                    }
                }
            }
        }

        if let Some(txt) = files.text("settings/music/MusicSet.txt") {
            for line in txt.lines().skip(1) {
                let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                let Ok(map_id) = cols.first().map(|s| s.trim()).unwrap_or("").parse::<i32>() else {
                    continue;
                };
                let file = cols.get(1).map(|s| s.trim()).unwrap_or("");
                if file.is_empty() {
                    continue;
                }
                let vol = cols
                    .get(2)
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .unwrap_or(100.0)
                    .clamp(0.0, 100.0)
                    / 100.0;
                out.map_music.insert(map_id, (file.to_string(), vol));
            }
        }

        if let Some(txt) = files.text("settings/SoundList.txt") {
            let sections = parse_ini(&txt);
            if let Some(sec) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Ui")) {
                for idx in 0..=7 {
                    let Some(kind) = UiSound::from_index(idx) else { continue };
                    if let Some(raw) = sec.str(&idx.to_string()) {
                        if let Some(vpath) = normalize_sound_path(raw) {
                            out.ui_sounds.insert(kind, vpath);
                        }
                    }
                }
            }
            if let Some(sec) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Game")) {
                for (key, kind) in [
                    ("9", GameSound::LevelUp),
                    ("10", GameSound::LearnSkill),
                    ("13", GameSound::UseItem),
                ] {
                    if let Some(raw) = sec.str(key) {
                        if let Some(vpath) = normalize_sound_path(raw) {
                            out.game_sounds.insert(kind, vpath);
                        }
                    }
                }
            }
        }

        if let Some(txt) = files.text("settings/npcres/主角动作声音表.txt") {
            let rows: Vec<Vec<&str>> = txt
                .lines()
                .map(|l| l.trim_end_matches('\r').split('\t').map(str::trim).collect())
                .collect();
            if let Some(man_col) = rows.first().and_then(|h| {
                h.iter()
                    .position(|c| *c == "男主角" || c.eq_ignore_ascii_case("MainMan"))
            }) {
                for (act_names, action) in [
                    (&["空手走路", "FreeWalk", "NormalWalk"][..], PlayerAction::Walk),
                    (&["空手跑步", "FreeRun", "NormalRun"][..], PlayerAction::Run),
                    (&["空手攻击", "FreeAttack"][..], PlayerAction::Attack),
                    (&["暗器投掷", "DartThrow", "FreeMagic"][..], PlayerAction::Magic),
                    (&["空手受伤", "FreeWound"][..], PlayerAction::Hurt),
                    (&["空手死亡", "FreeDie"][..], PlayerAction::Dead),
                ] {
                    if let Some(cell) = rows
                        .iter()
                        .skip(1)
                        .find(|r| {
                            r.first()
                                .copied()
                                .is_some_and(|first| act_names.iter().any(|n| first.eq_ignore_ascii_case(n)))
                        })
                        .and_then(|r| r.get(man_col))
                    {
                        if let Some(vpath) = normalize_sound_path(cell) {
                            out.player_sounds.insert(action, vpath);
                        }
                    }
                }
            }
        }

        if let Some(txt) = files.text("settings/npcres/npc动作声音表.txt") {
            for line in txt.lines().skip(1) {
                let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').map(str::trim).collect();
                let Some(res) = cols.first().filter(|s| !s.is_empty()) else {
                    continue;
                };
                for (idx, act) in [(8usize, NpcAction::Hurt), (9, NpcAction::Dead), (10, NpcAction::Attack)] {
                    if let Some(cell) = cols.get(idx).filter(|s| !s.is_empty()) {
                        if let Some(vpath) = normalize_sound_path(cell) {
                            out.npc_sounds.insert(((*res).to_string(), act), vpath);
                        }
                    }
                }
            }
        }

        info!(
            "audio tables: {} title tracks, {} map tracks, {} ui sounds, {} player sounds",
            out.title_music.len(),
            out.map_music.len(),
            out.ui_sounds.len(),
            out.player_sounds.len()
        );
        out
    }
}

fn file_ext(vpath: &str) -> Option<String> {
    vpath
        .rsplit(['/', '\\'])
        .next()
        .and_then(|f| f.rsplit_once('.'))
        .map(|(_, ext)| ext.to_ascii_lowercase())
}

fn open_format(
    bytes: Arc<[u8]>,
    hint_ext: Option<&str>,
) -> Result<(Box<dyn FormatReader>, Box<dyn Decoder>, u32, u32), String> {
    let mut hint = Hint::new();
    if let Some(ext) = hint_ext {
        hint.with_extension(ext);
    }
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("probe audio: {e}"))?;
    let format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| "no audio track".to_string())?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(OUT_RATE);
    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("make decoder: {e}"))?;
    Ok((format, decoder, track_id, src_rate))
}

fn push_stereo_f32(decoded: AudioBufferRef<'_>, out: &mut Vec<f32>) -> u32 {
    let spec = *decoded.spec();
    let rate = spec.rate;
    let channels = spec.channels.count();
    let frames = decoded.frames();
    if channels == 0 || frames == 0 {
        return rate;
    }
    let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
    buf.copy_interleaved_ref(decoded);
    let samples = buf.samples();
    if channels == 1 {
        out.reserve(samples.len() * 2);
        for &s in samples {
            out.push(s);
            out.push(s);
        }
    } else {
        out.reserve(frames * 2);
        for frame in samples.chunks_exact(channels) {
            out.push(frame[0]);
            out.push(frame[1]);
        }
    }
    rate
}

pub(crate) struct BgmStream {
    bytes: Arc<[u8]>,
    hint_ext: Option<String>,
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    src_rate: u32,
    pending: Vec<f32>,
    pending_pos: f64,
    looping: bool,
    ended: bool,
    decoded_since_open: bool,
    gain: f32,
}

impl BgmStream {
    pub(crate) fn open(
        bytes: Arc<[u8]>,
        hint_ext: Option<String>,
        gain: f32,
        looping: bool,
    ) -> Result<Self, String> {
        let (format, decoder, track_id, src_rate) =
            open_format(bytes.clone(), hint_ext.as_deref())?;
        Ok(Self {
            bytes,
            hint_ext,
            format,
            decoder,
            track_id,
            src_rate,
            pending: Vec::with_capacity(8192),
            pending_pos: 0.0,
            looping,
            ended: false,
            decoded_since_open: false,
            gain,
        })
    }

    fn reset_decoder(&mut self) -> Result<(), String> {
        let Some(track) = self.format.tracks().iter().find(|t| t.id == self.track_id) else {
            return Err("missing audio track on reset".into());
        };
        self.decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("reset decoder: {e}"))?;
        Ok(())
    }

    fn reopen_loop(&mut self) -> bool {
        if !self.looping || !self.decoded_since_open {
            return false;
        }
        match open_format(self.bytes.clone(), self.hint_ext.as_deref()) {
            Ok((format, decoder, track_id, src_rate)) => {
                self.format = format;
                self.decoder = decoder;
                self.track_id = track_id;
                self.src_rate = src_rate;
                self.decoded_since_open = false;
                true
            }
            Err(e) => {
                warn!("bgm loop reopen failed: {e}");
                false
            }
        }
    }

    fn pump_packet(&mut self) {
        while !self.ended {
            match self.format.next_packet() {
                Ok(packet) => {
                    if packet.track_id() != self.track_id {
                        continue;
                    }
                    match self.decoder.decode(&packet) {
                        Ok(decoded) => {
                            let before = self.pending.len();
                            self.src_rate = push_stereo_f32(decoded, &mut self.pending);
                            if self.pending.len() > before {
                                self.decoded_since_open = true;
                                return;
                            }
                        }
                        Err(SymphoniaError::DecodeError(_)) => continue,
                        Err(SymphoniaError::ResetRequired) => {
                            if self.reset_decoder().is_err() {
                                self.ended = true;
                                return;
                            }
                        }
                        Err(_) => {
                            self.ended = true;
                            return;
                        }
                    }
                }
                Err(SymphoniaError::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => {
                    if !self.reopen_loop() {
                        self.ended = true;
                        return;
                    }
                }
                Err(SymphoniaError::ResetRequired) => {
                    if self.reset_decoder().is_err() {
                        self.ended = true;
                        return;
                    }
                }
                Err(_) => {
                    self.ended = true;
                    return;
                }
            }
        }
    }

    pub(crate) fn mix_into(&mut self, dst: &mut [f32], scale: f32) -> bool {
        let total_gain = self.gain * scale;
        for out_frame in dst.chunks_exact_mut(2) {
            let drop = (self.pending_pos.floor() as usize).min(self.pending.len() / 2);
            if drop > 0 {
                self.pending.drain(..drop * 2);
                self.pending_pos -= drop as f64;
            }
            while !self.ended && (self.pending.len() / 2) < (self.pending_pos.floor() as usize + 2) {
                self.pump_packet();
            }
            let frames_avail = self.pending.len() / 2;
            let i0 = self.pending_pos.floor() as usize;
            if i0 >= frames_avail {
                return false;
            }
            let i1 = (i0 + 1).min(frames_avail - 1);
            let frac = (self.pending_pos - i0 as f64) as f32;
            let l = self.pending[i0 * 2] + (self.pending[i1 * 2] - self.pending[i0 * 2]) * frac;
            let r = self.pending[i0 * 2 + 1]
                + (self.pending[i1 * 2 + 1] - self.pending[i0 * 2 + 1]) * frac;
            out_frame[0] += l * total_gain;
            out_frame[1] += r * total_gain;
            self.pending_pos += self.src_rate as f64 / OUT_RATE as f64;
        }
        true
    }
}

/// Extracts the raw MP3 payload from a RIFF/WAVE file encoded with format tag `0x0055`
/// (MPEG Layer 3 inside `.wav`, e.g. `\sound\skill\推山填海.wav`).
fn extract_riff_mp3_payload(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut is_mp3 = false;
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let data_start = pos + 8;
        let data_end = data_start.saturating_add(size).min(bytes.len());
        if id == b"fmt " && data_end - data_start >= 2 {
            let tag = u16::from_le_bytes(bytes[data_start..data_start + 2].try_into().ok()?);
            is_mp3 = tag == 0x0055;
        } else if id == b"data" && is_mp3 && data_end > data_start {
            return Some(bytes[data_start..data_end].to_vec());
        }
        pos = data_start.saturating_add(size + (size & 1));
    }
    None
}

pub(crate) fn decode_sfx_44100(bytes: Vec<u8>, hint_ext: Option<&str>) -> Result<Vec<f32>, String> {
    let mp3_fallback = extract_riff_mp3_payload(&bytes);
    let (mut format, mut decoder, track_id, mut src_rate) = match open_format(Arc::from(bytes), hint_ext) {
        Ok(ok) => ok,
        Err(err) => match mp3_fallback {
            Some(mp3) => open_format(Arc::from(mp3), Some("mp3"))?,
            None => return Err(err),
        },
    };
    let mut raw: Vec<f32> = Vec::new();
    loop {
        match format.next_packet() {
            Ok(packet) => {
                if packet.track_id() != track_id {
                    continue;
                }
                match decoder.decode(&packet) {
                    Ok(decoded) => {
                        src_rate = push_stereo_f32(decoded, &mut raw);
                    }
                    Err(SymphoniaError::DecodeError(_)) => continue,
                    Err(SymphoniaError::ResetRequired) => {
                        let Some(track) = format.tracks().iter().find(|t| t.id == track_id) else {
                            break;
                        };
                        decoder = symphonia::default::get_codecs()
                            .make(&track.codec_params, &DecoderOptions::default())
                            .map_err(|e| format!("sfx reset decoder: {e}"))?;
                    }
                    Err(_) => break,
                }
            }
            Err(SymphoniaError::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(SymphoniaError::ResetRequired) => continue,
            Err(_) => break,
        }
    }
    if raw.is_empty() {
        return Err("empty audio stream".into());
    }
    let in_frames = raw.len() / 2;
    if src_rate == OUT_RATE || in_frames < 2 {
        return Ok(raw);
    }
    let out_frames = ((in_frames as u64 * OUT_RATE as u64) / src_rate as u64).max(1) as usize;
    let mut resampled = Vec::with_capacity(out_frames * 2);
    let step = src_rate as f64 / OUT_RATE as f64;
    for o in 0..out_frames {
        let pos = o as f64 * step;
        let i0 = (pos.floor() as usize).min(in_frames - 1);
        let i1 = (i0 + 1).min(in_frames - 1);
        let t = (pos - i0 as f64) as f32;
        resampled.push(raw[i0 * 2] + (raw[i1 * 2] - raw[i0 * 2]) * t);
        resampled.push(raw[i0 * 2 + 1] + (raw[i1 * 2 + 1] - raw[i0 * 2 + 1]) * t);
    }
    Ok(resampled)
}

#[cfg(target_os = "macos")]
mod coreaudio {
    use std::ffi::c_void;
    use std::sync::mpsc::{channel, Receiver, Sender};

    use libloading::Library;

    use super::{CHUNK_FRAMES, OUT_RATE};

    const AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    const LINEAR_PCM_FLAG_IS_SIGNED_INTEGER: u32 = 1 << 2;
    const LINEAR_PCM_FLAG_IS_PACKED: u32 = 1 << 3;
    const NUM_BUFFERS: usize = 4;

    #[repr(C)]
    struct AudioStreamBasicDescription {
        sample_rate: f64,
        format_id: u32,
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct AudioQueueBuffer {
        audio_data_bytes_capacity: u32,
        audio_data: *mut c_void,
        audio_data_byte_size: u32,
        user_data: *mut c_void,
        packet_description_capacity: u32,
        packet_descriptions: *const c_void,
        packet_description_count: u32,
    }

    type AudioQueueOutputCallback =
        unsafe extern "C" fn(user_data: *mut c_void, aq: *mut c_void, buf: *mut AudioQueueBuffer);

    type AqNewOutputFn = unsafe extern "C" fn(
        format: *const AudioStreamBasicDescription,
        callback: AudioQueueOutputCallback,
        user_data: *mut c_void,
        run_loop: *mut c_void,
        run_loop_mode: *const c_void,
        flags: u32,
        out_aq: *mut *mut c_void,
    ) -> i32;
    type AqAllocateBufferFn = unsafe extern "C" fn(
        aq: *mut c_void,
        buffer_byte_size: u32,
        out_buffer: *mut *mut AudioQueueBuffer,
    ) -> i32;
    type AqEnqueueBufferFn = unsafe extern "C" fn(
        aq: *mut c_void,
        buffer: *mut AudioQueueBuffer,
        num_packet_descs: u32,
        packet_descs: *const c_void,
    ) -> i32;
    type AqStartFn = unsafe extern "C" fn(aq: *mut c_void, start_time: *const c_void) -> i32;
    type AqStopFn = unsafe extern "C" fn(aq: *mut c_void, immediate: u8) -> i32;
    type AqDisposeFn = unsafe extern "C" fn(aq: *mut c_void, immediate: u8) -> i32;

    unsafe extern "C" fn aq_callback(
        user_data: *mut c_void,
        _aq: *mut c_void,
        buf: *mut AudioQueueBuffer,
    ) {
        if !user_data.is_null() {
            let tx = &*(user_data as *const Sender<usize>);
            let _ = tx.send(buf as usize);
        }
    }

    pub struct CoreAudioQueue {
        _lib: Library,
        queue: *mut c_void,
        user_data: *mut Sender<usize>,
        free_rx: Receiver<usize>,
        started: bool,
        enqueue_fn: AqEnqueueBufferFn,
        start_fn: AqStartFn,
        stop_fn: AqStopFn,
        dispose_fn: AqDisposeFn,
    }

    impl CoreAudioQueue {
        pub fn open() -> Option<Self> {
            unsafe {
                let lib = Library::new(
                    "/System/Library/Frameworks/AudioToolbox.framework/AudioToolbox",
                )
                .ok()?;
                let new_output_fn: AqNewOutputFn = *lib.get(b"AudioQueueNewOutput\0").ok()?;
                let alloc_buf_fn: AqAllocateBufferFn =
                    *lib.get(b"AudioQueueAllocateBuffer\0").ok()?;
                let enqueue_fn: AqEnqueueBufferFn = *lib.get(b"AudioQueueEnqueueBuffer\0").ok()?;
                let start_fn: AqStartFn = *lib.get(b"AudioQueueStart\0").ok()?;
                let stop_fn: AqStopFn = *lib.get(b"AudioQueueStop\0").ok()?;
                let dispose_fn: AqDisposeFn = *lib.get(b"AudioQueueDispose\0").ok()?;

                let asbd = AudioStreamBasicDescription {
                    sample_rate: OUT_RATE as f64,
                    format_id: AUDIO_FORMAT_LINEAR_PCM,
                    format_flags: LINEAR_PCM_FLAG_IS_SIGNED_INTEGER | LINEAR_PCM_FLAG_IS_PACKED,
                    bytes_per_packet: 4,
                    frames_per_packet: 1,
                    bytes_per_frame: 4,
                    channels_per_frame: 2,
                    bits_per_channel: 16,
                    reserved: 0,
                };

                let (free_tx, free_rx) = channel::<usize>();
                let user_data = Box::into_raw(Box::new(free_tx));
                let mut queue: *mut c_void = std::ptr::null_mut();

                let status = new_output_fn(
                    &asbd,
                    aq_callback,
                    user_data.cast(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    0,
                    &mut queue,
                );
                if status != 0 || queue.is_null() {
                    drop(Box::from_raw(user_data));
                    return None;
                }

                let buf_bytes = (CHUNK_FRAMES * 2 * std::mem::size_of::<i16>()) as u32;
                for _ in 0..NUM_BUFFERS {
                    let mut buf: *mut AudioQueueBuffer = std::ptr::null_mut();
                    if alloc_buf_fn(queue, buf_bytes, &mut buf) != 0 || buf.is_null() {
                        dispose_fn(queue, 1);
                        drop(Box::from_raw(user_data));
                        return None;
                    }
                    let _ = (&*user_data).send(buf as usize);
                }

                Some(Self {
                    _lib: lib,
                    queue,
                    user_data,
                    free_rx,
                    started: false,
                    enqueue_fn,
                    start_fn,
                    stop_fn,
                    dispose_fn,
                })
            }
        }

        pub fn write(&mut self, samples: &[i16]) -> bool {
            let bytes: &[u8] = unsafe {
                std::slice::from_raw_parts(
                    samples.as_ptr().cast::<u8>(),
                    std::mem::size_of_val(samples),
                )
            };
            let mut offset = 0usize;
            while offset < bytes.len() {
                let Ok(buf_addr) = self.free_rx.recv() else {
                    return false;
                };
                let buf = buf_addr as *mut AudioQueueBuffer;
                unsafe {
                    let cap = (*buf).audio_data_bytes_capacity as usize;
                    let n = (bytes.len() - offset).min(cap);
                    std::ptr::copy_nonoverlapping(
                        bytes.as_ptr().add(offset),
                        (*buf).audio_data.cast::<u8>(),
                        n,
                    );
                    (*buf).audio_data_byte_size = n as u32;
                    if (self.enqueue_fn)(self.queue, buf, 0, std::ptr::null()) != 0 {
                        return false;
                    }
                    if !self.started {
                        if (self.start_fn)(self.queue, std::ptr::null()) != 0 {
                            return false;
                        }
                        self.started = true;
                    }
                    offset += n;
                }
            }
            true
        }
    }

    impl Drop for CoreAudioQueue {
        fn drop(&mut self) {
            unsafe {
                if !self.queue.is_null() {
                    (self.stop_fn)(self.queue, 1);
                    (self.dispose_fn)(self.queue, 1);
                    self.queue = std::ptr::null_mut();
                }
                if !self.user_data.is_null() {
                    drop(Box::from_raw(self.user_data));
                    self.user_data = std::ptr::null_mut();
                }
            }
        }
    }
}

#[cfg(windows)]
mod winmm {
    use std::ffi::c_void;

    use libloading::Library;

    use super::{CHUNK_FRAMES, OUT_RATE};

    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_EVENT: u32 = 0x0005_0000;
    const WHDR_INQUEUE: u32 = 0x10;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 0x102;
    const NUM_BUFFERS: usize = 4;
    const BUF_SAMPLES: usize = CHUNK_FRAMES * 2;
    const WAIT_MS: u32 = 250;
    /// Give up when the device plays nothing for `MAX_STALLS * WAIT_MS`.
    const MAX_STALLS: u32 = 8;

    #[repr(C, packed)]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        data: *mut u8,
        buffer_length: u32,
        bytes_recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut WaveHdr,
        reserved: usize,
    }

    const HDR_SIZE: u32 = std::mem::size_of::<WaveHdr>() as u32;

    type WaveOutOpenFn = unsafe extern "system" fn(
        out_handle: *mut *mut c_void,
        device_id: u32,
        format: *const WaveFormatEx,
        callback: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    type WaveOutHdrFn =
        unsafe extern "system" fn(handle: *mut c_void, hdr: *mut WaveHdr, size: u32) -> u32;
    type WaveOutHandleFn = unsafe extern "system" fn(handle: *mut c_void) -> u32;
    type CreateEventFn = unsafe extern "system" fn(
        attributes: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    type WaitForSingleObjectFn = unsafe extern "system" fn(handle: *mut c_void, ms: u32) -> u32;
    type CloseHandleFn = unsafe extern "system" fn(handle: *mut c_void) -> i32;

    pub struct WaveOut {
        _winmm: Library,
        _kernel32: Library,
        handle: *mut c_void,
        /// Auto-reset event the device signals each time it finishes a buffer.
        event: *mut c_void,
        /// The device plays the buffers in the order written, so `next` is always the oldest.
        headers: Vec<*mut WaveHdr>,
        next: usize,
        write_fn: WaveOutHdrFn,
        unprepare_fn: WaveOutHdrFn,
        reset_fn: WaveOutHandleFn,
        close_fn: WaveOutHandleFn,
        wait_fn: WaitForSingleObjectFn,
        close_handle_fn: CloseHandleFn,
    }

    impl WaveOut {
        pub fn open() -> Option<Self> {
            unsafe {
                let winmm = Library::new("winmm.dll").ok()?;
                let kernel32 = Library::new("kernel32.dll").ok()?;
                let open_fn: WaveOutOpenFn = *winmm.get(b"waveOutOpen\0").ok()?;
                let prepare_fn: WaveOutHdrFn = *winmm.get(b"waveOutPrepareHeader\0").ok()?;
                let unprepare_fn: WaveOutHdrFn = *winmm.get(b"waveOutUnprepareHeader\0").ok()?;
                let write_fn: WaveOutHdrFn = *winmm.get(b"waveOutWrite\0").ok()?;
                let reset_fn: WaveOutHandleFn = *winmm.get(b"waveOutReset\0").ok()?;
                let close_fn: WaveOutHandleFn = *winmm.get(b"waveOutClose\0").ok()?;
                let create_event_fn: CreateEventFn = *kernel32.get(b"CreateEventW\0").ok()?;
                let wait_fn: WaitForSingleObjectFn =
                    *kernel32.get(b"WaitForSingleObject\0").ok()?;
                let close_handle_fn: CloseHandleFn = *kernel32.get(b"CloseHandle\0").ok()?;

                let event = create_event_fn(std::ptr::null(), 0, 0, std::ptr::null());
                if event.is_null() {
                    return None;
                }
                let format = WaveFormatEx {
                    format_tag: WAVE_FORMAT_PCM,
                    channels: 2,
                    samples_per_sec: OUT_RATE,
                    avg_bytes_per_sec: OUT_RATE * 4,
                    block_align: 4,
                    bits_per_sample: 16,
                    cb_size: 0,
                };
                let mut handle: *mut c_void = std::ptr::null_mut();
                let status =
                    open_fn(&mut handle, WAVE_MAPPER, &format, event as usize, 0, CALLBACK_EVENT);
                if status != 0 || handle.is_null() {
                    close_handle_fn(event);
                    return None;
                }

                // From here `Drop` releases the device, the event and the prepared buffers.
                let mut out = Self {
                    _winmm: winmm,
                    _kernel32: kernel32,
                    handle,
                    event,
                    headers: Vec::with_capacity(NUM_BUFFERS),
                    next: 0,
                    write_fn,
                    unprepare_fn,
                    reset_fn,
                    close_fn,
                    wait_fn,
                    close_handle_fn,
                };
                for _ in 0..NUM_BUFFERS {
                    let data = Box::into_raw(vec![0i16; BUF_SAMPLES].into_boxed_slice());
                    let hdr = Box::into_raw(Box::new(WaveHdr {
                        data: data.cast(),
                        buffer_length: (BUF_SAMPLES * std::mem::size_of::<i16>()) as u32,
                        bytes_recorded: 0,
                        user: 0,
                        flags: 0,
                        loops: 0,
                        next: std::ptr::null_mut(),
                        reserved: 0,
                    }));
                    if prepare_fn(handle, hdr, HDR_SIZE) != 0 {
                        free_buffer(hdr);
                        return None;
                    }
                    out.headers.push(hdr);
                }
                Some(out)
            }
        }

        /// Blocks until the device has played the buffer of `hdr`.
        fn wait_free(&self, hdr: *mut WaveHdr) -> bool {
            let mut stalls = 0;
            // The device clears the flag from its own thread.
            while unsafe { std::ptr::addr_of!((*hdr).flags).read_volatile() } & WHDR_INQUEUE != 0 {
                match unsafe { (self.wait_fn)(self.event, WAIT_MS) } {
                    WAIT_OBJECT_0 => stalls = 0,
                    WAIT_TIMEOUT => {
                        stalls += 1;
                        if stalls >= MAX_STALLS {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            true
        }

        pub fn write(&mut self, samples: &[i16]) -> bool {
            let mut offset = 0usize;
            while offset < samples.len() {
                let hdr = self.headers[self.next];
                if !self.wait_free(hdr) {
                    return false;
                }
                let n = (samples.len() - offset).min(BUF_SAMPLES);
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        samples.as_ptr().add(offset),
                        (*hdr).data.cast::<i16>(),
                        n,
                    );
                    (*hdr).buffer_length = (n * std::mem::size_of::<i16>()) as u32;
                    if (self.write_fn)(self.handle, hdr, HDR_SIZE) != 0 {
                        return false;
                    }
                }
                self.next = (self.next + 1) % self.headers.len();
                offset += n;
            }
            true
        }
    }

    unsafe fn free_buffer(hdr: *mut WaveHdr) {
        let hdr = Box::from_raw(hdr);
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            hdr.data.cast::<i16>(),
            BUF_SAMPLES,
        )));
    }

    impl Drop for WaveOut {
        fn drop(&mut self) {
            unsafe {
                // Hands every queued buffer back, so they can be unprepared.
                (self.reset_fn)(self.handle);
                for hdr in self.headers.drain(..) {
                    (self.unprepare_fn)(self.handle, hdr, HDR_SIZE);
                    free_buffer(hdr);
                }
                (self.close_fn)(self.handle);
                (self.close_handle_fn)(self.event);
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
#[repr(C)]
struct PaSampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[cfg(not(target_os = "macos"))]
#[repr(C)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

#[cfg(not(target_os = "macos"))]
type PaSimpleNewFn = unsafe extern "C" fn(
    server: *const c_char,
    name: *const c_char,
    dir: c_int,
    dev: *const c_char,
    stream_name: *const c_char,
    ss: *const PaSampleSpec,
    map: *const c_void,
    attr: *const PaBufferAttr,
    error: *mut c_int,
) -> *mut c_void;
#[cfg(not(target_os = "macos"))]
type PaSimpleWriteFn =
    unsafe extern "C" fn(s: *mut c_void, data: *const c_void, bytes: usize, error: *mut c_int) -> c_int;
#[cfg(not(target_os = "macos"))]
type PaSimpleFreeFn = unsafe extern "C" fn(s: *mut c_void);

#[cfg(not(target_os = "macos"))]
struct PulseSimple {
    _lib: Library,
    handle: *mut c_void,
    write_fn: PaSimpleWriteFn,
    free_fn: PaSimpleFreeFn,
}

#[cfg(not(target_os = "macos"))]
impl PulseSimple {
    fn open() -> Option<Self> {
        unsafe {
            let lib = Library::new("libpulse-simple.so.0").ok()?;
            let new_fn: PaSimpleNewFn = *lib.get(b"pa_simple_new\0").ok()?;
            let write_fn: PaSimpleWriteFn = *lib.get(b"pa_simple_write\0").ok()?;
            let free_fn: PaSimpleFreeFn = *lib.get(b"pa_simple_free\0").ok()?;

            let ss = PaSampleSpec {
                format: 3, // PA_SAMPLE_S16LE
                rate: OUT_RATE,
                channels: 2,
            };
            let attr = PaBufferAttr {
                maxlength: u32::MAX,
                tlength: (OUT_RATE * 4) / 15,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: u32::MAX,
            };
            let mut err: c_int = 0;
            let handle = new_fn(
                std::ptr::null(),
                c"jxonline-rust".as_ptr(),
                1, // PA_STREAM_PLAYBACK
                std::ptr::null(),
                c"game".as_ptr(),
                &ss,
                std::ptr::null(),
                &attr,
                &mut err,
            );
            if handle.is_null() {
                return None;
            }
            Some(Self {
                _lib: lib,
                handle,
                write_fn,
                free_fn,
            })
        }
    }

    fn write(&mut self, samples: &[i16]) -> bool {
        let mut err: c_int = 0;
        let rc = unsafe {
            (self.write_fn)(
                self.handle,
                samples.as_ptr().cast(),
                std::mem::size_of_val(samples),
                &mut err,
            )
        };
        rc == 0
    }
}

#[cfg(not(target_os = "macos"))]
impl Drop for PulseSimple {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { (self.free_fn)(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }
}

#[cfg(not(target_os = "macos"))]
type SndPcmOpenFn = unsafe extern "C" fn(
    pcm: *mut *mut c_void,
    name: *const c_char,
    stream: c_int,
    mode: c_int,
) -> c_int;
#[cfg(not(target_os = "macos"))]
type SndPcmSetParamsFn = unsafe extern "C" fn(
    pcm: *mut c_void,
    format: c_int,
    access: c_int,
    channels: c_uint,
    rate: c_uint,
    soft_resample: c_int,
    latency: c_uint,
) -> c_int;
#[cfg(not(target_os = "macos"))]
type SndPcmWriteiFn =
    unsafe extern "C" fn(pcm: *mut c_void, buffer: *const c_void, size: c_ulong) -> c_long;
#[cfg(not(target_os = "macos"))]
type SndPcmRecoverFn = unsafe extern "C" fn(pcm: *mut c_void, err: c_int, silent: c_int) -> c_int;
#[cfg(not(target_os = "macos"))]
type SndPcmCloseFn = unsafe extern "C" fn(pcm: *mut c_void) -> c_int;

#[cfg(not(target_os = "macos"))]
struct AlsaPcm {
    _lib: Library,
    pcm: *mut c_void,
    writei_fn: SndPcmWriteiFn,
    recover_fn: SndPcmRecoverFn,
    close_fn: SndPcmCloseFn,
}

#[cfg(not(target_os = "macos"))]
impl AlsaPcm {
    fn open() -> Option<Self> {
        unsafe {
            let lib = Library::new("libasound.so.2").ok()?;
            let open_fn: SndPcmOpenFn = *lib.get(b"snd_pcm_open\0").ok()?;
            let set_params_fn: SndPcmSetParamsFn = *lib.get(b"snd_pcm_set_params\0").ok()?;
            let writei_fn: SndPcmWriteiFn = *lib.get(b"snd_pcm_writei\0").ok()?;
            let recover_fn: SndPcmRecoverFn = *lib.get(b"snd_pcm_recover\0").ok()?;
            let close_fn: SndPcmCloseFn = *lib.get(b"snd_pcm_close\0").ok()?;

            let mut pcm: *mut c_void = std::ptr::null_mut();
            if open_fn(&mut pcm, c"default".as_ptr(), 0, 0) != 0 || pcm.is_null() {
                return None;
            }
            // SND_PCM_FORMAT_S16_LE=2, SND_PCM_ACCESS_RW_INTERLEAVED=3
            if set_params_fn(pcm, 2, 3, 2, OUT_RATE, 1, 60_000) != 0 {
                close_fn(pcm);
                return None;
            }
            Some(Self {
                _lib: lib,
                pcm,
                writei_fn,
                recover_fn,
                close_fn,
            })
        }
    }

    fn write(&mut self, samples: &[i16]) -> bool {
        let mut frame_off = 0usize;
        let total_frames = samples.len() / 2;
        while frame_off < total_frames {
            let ptr = unsafe { samples.as_ptr().add(frame_off * 2).cast() };
            let rc = unsafe { (self.writei_fn)(self.pcm, ptr, (total_frames - frame_off) as c_ulong) };
            if rc < 0 {
                let rec = unsafe { (self.recover_fn)(self.pcm, rc as c_int, 1) };
                if rec < 0 {
                    return false;
                }
            } else if rc == 0 {
                return false;
            } else {
                frame_off += rc as usize;
            }
        }
        true
    }
}

#[cfg(not(target_os = "macos"))]
impl Drop for AlsaPcm {
    fn drop(&mut self) {
        if !self.pcm.is_null() {
            unsafe { (self.close_fn)(self.pcm) };
            self.pcm = std::ptr::null_mut();
        }
    }
}

enum AudioBackend {
    #[cfg(target_os = "macos")]
    CoreAudio(coreaudio::CoreAudioQueue),
    #[cfg(windows)]
    WinMm(winmm::WaveOut),
    #[cfg(not(target_os = "macos"))]
    Pulse(PulseSimple),
    #[cfg(not(target_os = "macos"))]
    Alsa(AlsaPcm),
}

impl AudioBackend {
    fn open() -> Option<Self> {
        if std::env::var_os("JX_NO_AUDIO").is_some() {
            info!("audio disabled via JX_NO_AUDIO");
            return None;
        }
        #[cfg(target_os = "macos")]
        {
            if let Some(ca) = coreaudio::CoreAudioQueue::open() {
                info!("audio backend: CoreAudio AudioQueue ({OUT_RATE} Hz stereo)");
                return Some(Self::CoreAudio(ca));
            }
        }
        #[cfg(windows)]
        {
            if let Some(w) = winmm::WaveOut::open() {
                info!("audio backend: WinMM waveOut ({OUT_RATE} Hz stereo)");
                return Some(Self::WinMm(w));
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            if let Some(p) = PulseSimple::open() {
                info!("audio backend: pulse-simple ({OUT_RATE} Hz stereo)");
                return Some(Self::Pulse(p));
            }
            if let Some(a) = AlsaPcm::open() {
                info!("audio backend: alsa default ({OUT_RATE} Hz stereo)");
                return Some(Self::Alsa(a));
            }
        }
        warn!("audio output unavailable; running muted");
        None
    }

    fn write(&mut self, samples: &[i16]) -> bool {
        match self {
            #[cfg(target_os = "macos")]
            Self::CoreAudio(ca) => ca.write(samples),
            #[cfg(windows)]
            Self::WinMm(w) => w.write(samples),
            #[cfg(not(target_os = "macos"))]
            Self::Pulse(p) => p.write(samples),
            #[cfg(not(target_os = "macos"))]
            Self::Alsa(a) => a.write(samples),
        }
    }
}

enum AudioCmd {
    PlayMusic {
        vpath: String,
        volume: f32,
        looping: bool,
    },
    StopMusic,
    PlaySfx {
        vpath: String,
        volume: f32,
        tag: Option<&'static str>,
    },
    StopTag(&'static str),
    SetVolume {
        master: f32,
        muted: bool,
    },
    SetLevels(Levels),
}

/// Music and sound effect volume from the options window, 0 to 1. Both are applied on top of
/// the master volume.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Levels {
    music: f32,
    sound: f32,
}

impl Levels {
    const MUSIC_MIX: f32 = 0.65;
    const SOUND_MIX: f32 = 0.85;

    /// Gain of the music and of the sound effects.
    fn gains(self, master: f32) -> (f32, f32) {
        (master * Self::MUSIC_MIX * self.music, master * Self::SOUND_MIX * self.sound)
    }
}

struct ActiveVoice {
    samples: Arc<Vec<f32>>,
    cursor: usize,
    gain: f32,
    tag: Option<&'static str>,
}

fn mixer_thread(files: Files, mut backend: AudioBackend, rx: std::sync::mpsc::Receiver<AudioCmd>) {
    let mut bgm: Option<BgmStream> = None;
    let mut voices: Vec<ActiveVoice> = Vec::new();
    let mut sfx_cache: HashMap<String, Option<Arc<Vec<f32>>>> = HashMap::new();
    let mut master = 0.8f32;
    let mut muted = false;
    let mut levels = Levels { music: 1.0, sound: 1.0 };

    let mut mix_buf = [0.0f32; CHUNK_FRAMES * 2];
    let mut out_pcm = [0i16; CHUNK_FRAMES * 2];

    loop {
        loop {
            match rx.try_recv() {
                Ok(cmd) => match cmd {
                    AudioCmd::PlayMusic { vpath, volume, looping } => {
                        if let Some(bytes) = files.read(&vpath) {
                            let arc: Arc<[u8]> = Arc::from(bytes);
                            match BgmStream::open(arc, file_ext(&vpath), volume, looping) {
                                Ok(stream) => {
                                    info!("playing music: {vpath}");
                                    bgm = Some(stream);
                                }
                                Err(e) => warn!("failed to open music {vpath}: {e}"),
                            }
                        } else {
                            warn!("missing music {vpath}");
                        }
                    }
                    AudioCmd::StopMusic => bgm = None,
                    AudioCmd::PlaySfx { vpath, volume, tag } => {
                        if let Some(t) = tag {
                            if voices.iter().any(|v| v.tag == Some(t)) {
                                continue;
                            }
                        }
                        let k = key(&vpath);
                        let cached = sfx_cache.entry(k).or_insert_with(|| {
                            let bytes = files.read(&vpath)?;
                            match decode_sfx_44100(bytes, file_ext(&vpath).as_deref()) {
                                Ok(pcm) => Some(Arc::new(pcm)),
                                Err(e) => {
                                    warn!("bad sfx {vpath}: {e}");
                                    None
                                }
                            }
                        });
                        if let Some(samples) = cached.clone() {
                            if voices.len() >= MAX_ACTIVE_VOICES {
                                voices.remove(0);
                            }
                            voices.push(ActiveVoice {
                                samples,
                                cursor: 0,
                                gain: volume,
                                tag,
                            });
                        }
                    }
                    AudioCmd::StopTag(tag) => {
                        voices.retain(|v| v.tag != Some(tag));
                    }
                    AudioCmd::SetVolume { master: m, muted: mu } => {
                        master = m.clamp(0.0, 1.0);
                        muted = mu;
                    }
                    AudioCmd::SetLevels(l) => levels = l,
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }

        mix_buf.fill(0.0);
        let (music_gain, sound_gain) = levels.gains(if muted { 0.0 } else { master });

        if let Some(stream) = bgm.as_mut() {
            if !stream.mix_into(&mut mix_buf, music_gain) {
                bgm = None;
            }
        }

        voices.retain_mut(|v| {
            let gain = v.gain * sound_gain;
            let avail = v.samples.len().saturating_sub(v.cursor);
            let n = avail.min(mix_buf.len());
            for (dst, &src) in mix_buf[..n].iter_mut().zip(&v.samples[v.cursor..v.cursor + n]) {
                *dst += src * gain;
            }
            v.cursor += n;
            v.cursor < v.samples.len()
        });

        for (dst, &src) in out_pcm.iter_mut().zip(mix_buf.iter()) {
            *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
        }

        if !backend.write(&out_pcm) {
            warn!("audio output write failed; stopping mixer");
            return;
        }
    }
}

#[derive(Resource)]
pub struct Audio {
    tx: Sender<AudioCmd>,
    tables: AudioTables,
    current_music: Option<String>,
    master_vol: f32,
    muted: bool,
    files: Files,
}

impl Audio {
    /// An `Audio` with no sound tables and no mixer thread, for system tests.
    #[cfg(test)]
    pub fn silent() -> Self {
        Self {
            tx: channel::<AudioCmd>().0,
            tables: AudioTables::default(),
            current_music: None,
            master_vol: 0.0,
            muted: true,
            files: Files::scan_with_pak(std::path::Path::new("no-client-data"), None),
        }
    }

    pub fn start(files: Files) -> Self {
        let tables = AudioTables::load(&files);
        let (tx, rx) = channel::<AudioCmd>();
        let (ready_tx, ready_rx) = channel::<bool>();
        let f_clone = files.clone();
        if std::thread::Builder::new()
            .name("jx-audio".into())
            .spawn(move || {
                let Some(backend) = AudioBackend::open() else {
                    let _ = ready_tx.send(false);
                    return;
                };
                let _ = ready_tx.send(true);
                mixer_thread(f_clone, backend, rx);
            })
            .is_ok()
        {
            let _ = ready_rx.recv();
        }
        Self {
            tx,
            tables,
            current_music: None,
            master_vol: 0.8,
            muted: false,
            files,
        }
    }

    pub fn play_title_music(&mut self) {
        if self.tables.title_music.is_empty() {
            return;
        }
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0);
        let count = self.tables.title_music.len();
        let chosen = (0..count)
            .map(|off| &self.tables.title_music[(nanos + off) % count])
            .find(|p| self.files.exists(p))
            .cloned();
        if let Some(vpath) = chosen {
            self.current_music = Some(key(&vpath));
            let _ = self.tx.send(AudioCmd::PlayMusic {
                vpath,
                volume: 1.0,
                looping: true,
            });
        }
    }

    pub fn play_map_music(&mut self, map_id: i32) {
        let Some((vpath, volume)) = self.tables.map_music.get(&map_id).cloned() else {
            warn!("no music configured for map {map_id}");
            self.current_music = None;
            let _ = self.tx.send(AudioCmd::StopMusic);
            return;
        };
        let k = key(&vpath);
        if self.current_music.as_deref() == Some(k.as_str()) {
            return;
        }
        self.current_music = Some(k);
        let _ = self.tx.send(AudioCmd::PlayMusic {
            vpath,
            volume,
            looping: true,
        });
    }

    pub fn play_ui(&self, kind: UiSound) {
        if let Some(vpath) = self.tables.ui_sounds.get(&kind) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.clone(),
                volume: 0.9,
                tag: None,
            });
        }
    }

    pub fn play_game(&self, kind: GameSound) {
        if let Some(vpath) = self.tables.game_sounds.get(&kind) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.clone(),
                volume: 0.9,
                tag: None,
            });
        }
    }

    pub fn play_player_action(&self, action: PlayerAction) {
        if let Some(vpath) = self.tables.player_sounds.get(&action) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.clone(),
                volume: 0.75,
                tag: Some("player_step"),
            });
        }
    }

    pub fn play_horse_action(&self, running: bool, sex: i32) {
        let vpath = match (sex != 0, running) {
            (false, true) => r"\Sound\sound_m14.wav",
            (false, false) => r"\Sound\sound_m13.wav",
            (true, true) => r"\Sound\sound_m33.wav",
            (true, false) => r"\Sound\sound_m32.wav",
        };
        let _ = self.tx.send(AudioCmd::PlaySfx {
            vpath: vpath.to_string(),
            volume: 0.78,
            tag: Some("player_step"),
        });
    }

    pub fn stop_player_action(&self) {
        let _ = self.tx.send(AudioCmd::StopTag("player_step"));
    }

    pub fn play_player_oneshot(&self, action: PlayerAction) {
        self.play_player_oneshot_for(action, 0, false);
    }

    pub fn play_player_oneshot_for(&self, action: PlayerAction, sex: i32, mounted: bool) {
        let override_wav = match (sex != 0, mounted, action) {
            (false, true, PlayerAction::Attack | PlayerAction::Attack2) => Some(r"\Sound\sound_m15.wav"),
            (false, true, PlayerAction::Magic) => Some(r"\Sound\sound_m17.wav"),
            (false, true, PlayerAction::Hurt) => Some(r"\Sound\sound_m18.wav"),
            (false, true, PlayerAction::Dead) => Some(r"\Sound\sound_m19.wav"),
            (true, true, PlayerAction::Attack | PlayerAction::Attack2) => Some(r"\Sound\sound_m34.wav"),
            (true, true, PlayerAction::Magic) => Some(r"\Sound\sound_m36.wav"),
            (true, true, PlayerAction::Hurt) => Some(r"\Sound\sound_m37.wav"),
            (true, true, PlayerAction::Dead) => Some(r"\Sound\sound_m38.wav"),
            (true, false, PlayerAction::Attack | PlayerAction::Attack2) => Some(r"\Sound\sound_m34.wav"),
            (true, false, PlayerAction::Magic) => Some(r"\Sound\sound_m36.wav"),
            (true, false, PlayerAction::Hurt) => Some(r"\Sound\sound_m37.wav"),
            (true, false, PlayerAction::Dead) => Some(r"\Sound\sound_m38.wav"),
            _ => None,
        };
        if let Some(vpath) = override_wav {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.to_string(),
                volume: 0.85,
                tag: None,
            });
            return;
        }
        let lookup_act = if action == PlayerAction::Attack2 {
            PlayerAction::Attack
        } else {
            action
        };
        if let Some(vpath) = self.tables.player_sounds.get(&lookup_act) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.clone(),
                volume: 0.85,
                tag: None,
            });
        }
    }

    pub fn play_npc_action(&self, res_type: &str, action: NpcAction) {
        if let Some(vpath) = self.tables.npc_sounds.get(&(res_type.to_string(), action)) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.clone(),
                volume: 0.75,
                tag: None,
            });
        }
    }

    pub fn play_skill_sfx(&self, vpath: &str) {
        let vpath = vpath.trim();
        if vpath.is_empty() || vpath == "0" {
            return;
        }
        if self.files.exists(vpath) {
            let _ = self.tx.send(AudioCmd::PlaySfx {
                vpath: vpath.to_string(),
                volume: 0.78,
                tag: None,
            });
        }
    }

    pub fn play_select_voice(&self, vpath: &str) {
        let _ = self.tx.send(AudioCmd::StopTag("select_voice"));
        let _ = self.tx.send(AudioCmd::PlaySfx {
            vpath: vpath.to_string(),
            volume: 0.9,
            tag: Some("select_voice"),
        });
    }

    pub fn stop_select_voice(&self) {
        let _ = self.tx.send(AudioCmd::StopTag("select_voice"));
    }

    /// Music and sound effect volume in percent.
    pub fn set_levels(&self, music: u8, sound: u8) {
        let levels = Levels { music: music as f32 / 100.0, sound: sound as f32 / 100.0 };
        let _ = self.tx.send(AudioCmd::SetLevels(levels));
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        let _ = self.tx.send(AudioCmd::SetVolume {
            master: self.master_vol,
            muted: self.muted,
        });
    }

    pub fn adjust_volume(&mut self, delta: f32) {
        self.master_vol = (self.master_vol + delta).clamp(0.0, 1.0);
        if delta > 0.0 && self.muted {
            self.muted = false;
        }
        let _ = self.tx.send(AudioCmd::SetVolume {
            master: self.master_vol,
            muted: self.muted,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn music_and_sound_volume_do_not_change_each_other() {
        let (music, sound) = Levels { music: 1.0, sound: 1.0 }.gains(0.8);
        assert_eq!(Levels { music: 0.0, sound: 1.0 }.gains(0.8), (0.0, sound));
        assert_eq!(Levels { music: 1.0, sound: 0.0 }.gains(0.8), (music, 0.0));
        assert_eq!(Levels { music: 1.0, sound: 1.0 }.gains(0.0), (0.0, 0.0));
    }

    fn client_files() -> Option<Files> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        root.is_dir().then(|| Files::scan(&root))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn parses_audio_tables_from_client_tree() {
        let Some(files) = client_files() else { return };
        let tables = AudioTables::load(&files);
        assert_eq!(tables.title_music.len(), 3);
        for track in &tables.title_music {
            assert!(files.find(track).is_some(), "missing title track {track}");
        }
        let (baling_bgm, baling_vol) = tables.map_music.get(&53).expect("map 53 music");
        assert!(baling_bgm.eq_ignore_ascii_case(r"\Music\Music150.mp3"));
        assert!((baling_vol - 0.93).abs() < 0.02);
        assert!(files.find(baling_bgm).is_some(), "missing map 53 track {baling_bgm}");

        for kind in [
            UiSound::WndOpenClose,
            UiSound::PopupOutgameWnd,
            UiSound::OverOutgameBtn,
        ] {
            let p = tables.ui_sounds.get(&kind).expect("ui sound entry");
            assert!(files.find(p).is_some(), "missing ui sound {p}");
        }

        let walk = tables.player_sounds.get(&PlayerAction::Walk).expect("walk sound");
        let run = tables.player_sounds.get(&PlayerAction::Run).expect("run sound");
        assert!(walk.to_ascii_lowercase().ends_with("sound_m39.wav"));
        assert!(run.to_ascii_lowercase().ends_with("sound_m40.wav"));
        assert!(files.find(walk).is_some(), "missing {walk}");
        assert!(files.find(run).is_some(), "missing {run}");

        for kind in [GameSound::LevelUp, GameSound::LearnSkill] {
            let p = tables.game_sounds.get(&kind).expect("game sound entry");
            assert!(files.find(p).is_some(), "missing game sound {p}");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn decodes_real_jx_wav_and_mp3() {
        let Some(files) = client_files() else { return };

        for wav in [
            "sound/sound_i002.wav",
            "sound/sound_m39.wav",
            "sound/sound_m40.wav",
        ] {
            let bytes = files.read(wav).expect("wav file present");
            let samples = decode_sfx_44100(bytes, Some("wav")).expect("wav decode");
            assert!(samples.len() > 1000, "{wav} decoded too short");
            assert!(samples.iter().any(|&s| s.abs() > 0.001), "{wav} decoded silent");
        }

        for mp3 in ["music/Music001.mp3", "music/Music150.mp3"] {
            let bytes: Arc<[u8]> = Arc::from(files.read(mp3).expect("mp3 file present"));
            let mut stream =
                BgmStream::open(bytes, Some("mp3".into()), 1.0, true).expect("mp3 open");
            let mut buf = vec![0.0f32; 4096 * 2];
            let mut peak = 0.0f32;
            // JX BGM tracks have up to ~0.7s leading silence before music fades in.
            for _ in 0..16 {
                buf.fill(0.0);
                assert!(stream.mix_into(&mut buf, 1.0), "{mp3} ended prematurely");
                peak = peak.max(buf.iter().fold(0.0f32, |m, &s| m.max(s.abs())));
                if peak > 0.001 {
                    break;
                }
            }
            assert!(peak > 0.001, "{mp3} decoded silent (peak={peak})");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn decodes_mp3_in_wav_sfx() {
        let Some(files) = client_files() else { return };
        let wav = r"\sound\skill\推山填海.wav";
        let bytes = files.read(wav).expect("mp3-in-wav file present");
        assert!(
            extract_riff_mp3_payload(&bytes).is_some(),
            "expected RIFF format tag 0x0055"
        );
        let samples = decode_sfx_44100(bytes, Some("wav")).expect("mp3-in-wav decode");
        assert!(samples.len() > 1000, "{wav} decoded too short");
        assert!(
            samples.iter().any(|&s| s.abs() > 0.001),
            "{wav} decoded silent"
        );
    }
}
