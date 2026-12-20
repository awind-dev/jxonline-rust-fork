//! Blocking TCP RPC client used by `gameserver` to talk to `goddess`.

use std::fmt;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Mutex;
use std::time::Duration;

use crate::protocol::{LadderEntry, Request, Response};
use crate::schema::{role_crc32, RoleData, RoleSummary};

#[derive(Debug, Clone)]
pub enum ClientError {
    Remote { code: String, message: String },
    Transport(String),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Remote { code, message } => write!(f, "{code}: {message}"),
            Self::Transport(msg) => write!(f, "transport error: {msg}"),
        }
    }
}

impl std::error::Error for ClientError {}

impl ClientError {
    pub fn remote_code(&self) -> Option<&str> {
        match self {
            Self::Remote { code, .. } => Some(code.as_str()),
            Self::Transport(_) => None,
        }
    }
}

struct Conn {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
}

impl Conn {
    fn connect(addr: &str, token: &str) -> Result<Self, String> {
        let sock_addr = addr
            .to_socket_addrs()
            .map_err(|e| e.to_string())?
            .next()
            .ok_or_else(|| format!("unable to resolve {addr}"))?;
        let stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(3))
            .map_err(|e| e.to_string())?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_nodelay(true);
        let reader_stream = stream.try_clone().map_err(|e| e.to_string())?;
        let mut conn = Self {
            writer: stream,
            reader: BufReader::new(reader_stream),
        };
        if !token.is_empty() {
            let line = format!(
                "{}\n",
                serde_json::to_string(&Request::Hello { token: token.to_string() })
                    .map_err(|e| e.to_string())?
            );
            conn.writer
                .write_all(line.as_bytes())
                .and_then(|_| conn.writer.flush())
                .map_err(|e| e.to_string())?;
            let mut resp_line = String::new();
            let n = conn.reader.read_line(&mut resp_line).map_err(|e| e.to_string())?;
            if n == 0 {
                return Err("goddess closed during handshake".to_string());
            }
            let resp: Response =
                serde_json::from_str(resp_line.trim()).map_err(|e| e.to_string())?;
            match resp {
                Response::Ok => {}
                Response::Error { code, message } => {
                    return Err(format!("goddess handshake failed: {code}: {message}"))
                }
                other => return Err(format!("unexpected handshake reply: {other:?}")),
            }
        }
        Ok(conn)
    }

    fn call(&mut self, req: &Request) -> Result<Response, String> {
        let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
        line.push('\n');
        self.writer
            .write_all(line.as_bytes())
            .and_then(|_| self.writer.flush())
            .map_err(|e| e.to_string())?;

        let mut resp_line = String::new();
        let n = self.reader.read_line(&mut resp_line).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed by goddess".to_string());
        }
        serde_json::from_str::<Response>(resp_line.trim()).map_err(|e| e.to_string())
    }
}

pub struct GoddessClient {
    addr: String,
    owner_id: String,
    token: String,
    conn: Mutex<Option<Conn>>,
}

impl GoddessClient {
    pub fn new(addr: impl Into<String>, owner_id: impl Into<String>) -> Self {
        Self {
            addr: addr.into(),
            owner_id: owner_id.into(),
            token: std::env::var("JX_INTERNAL_TOKEN").unwrap_or_default(),
            conn: Mutex::new(None),
        }
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    fn request(&self, req: &Request) -> Result<Response, ClientError> {
        let mut guard = self.conn.lock().expect("goddess client mutex");
        let mut last_err = String::new();
        for attempt in 0..2 {
            if guard.is_none() {
                match Conn::connect(&self.addr, &self.token) {
                    Ok(c) => *guard = Some(c),
                    Err(e) => return Err(ClientError::Transport(e)),
                }
            }
            if let Some(c) = guard.as_mut() {
                match c.call(req) {
                    Ok(Response::Error { code, message }) => {
                        return Err(ClientError::Remote { code, message });
                    }
                    Ok(resp) => return Ok(resp),
                    Err(e) => {
                        last_err = e;
                        *guard = None;
                        if attempt == 0 {
                            continue;
                        }
                    }
                }
            }
        }
        Err(ClientError::Transport(last_err))
    }

    pub fn ping(&self) -> Result<(usize, usize, usize), ClientError> {
        match self.request(&Request::Ping)? {
            Response::Pong {
                role_count,
                account_count,
                locked_count,
            } => Ok((role_count, account_count, locked_count)),
            other => Err(ClientError::Transport(format!("unexpected pong reply: {other:?}"))),
        }
    }

    pub fn auth_account(&self, account: &str, password: &str) -> Result<(bool, Vec<RoleSummary>), ClientError> {
        match self.request(&Request::AuthAccount {
            account: account.to_string(),
            password: password.to_string(),
        })? {
            Response::Auth { created, roles } => Ok((created, roles)),
            other => Err(ClientError::Transport(format!("unexpected auth reply: {other:?}"))),
        }
    }

    pub fn get_role_list(&self, account: &str) -> Result<Vec<RoleSummary>, ClientError> {
        match self.request(&Request::GetRoleList {
            account: account.to_string(),
        })? {
            Response::RoleList { roles } => Ok(roles),
            other => Err(ClientError::Transport(format!("unexpected role list reply: {other:?}"))),
        }
    }

    pub fn create_role(&self, role: RoleData) -> Result<(), ClientError> {
        let crc32 = role_crc32(&role);
        match self.request(&Request::CreateRole {
            role: Box::new(role),
            crc32,
        })? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Transport(format!("unexpected create reply: {other:?}"))),
        }
    }

    pub fn load_role(&self, name: &str) -> Result<RoleData, ClientError> {
        match self.request(&Request::LoadRole {
            name: name.to_string(),
            lock_owner: self.owner_id.clone(),
        })? {
            Response::Role { role } => Ok(*role),
            other => Err(ClientError::Transport(format!("unexpected load reply: {other:?}"))),
        }
    }

    pub fn save_role(&self, role: RoleData, unlock: bool) -> Result<(), ClientError> {
        let crc32 = role_crc32(&role);
        match self.request(&Request::SaveRole {
            role: Box::new(role),
            crc32,
            lock_owner: self.owner_id.clone(),
            unlock,
        })? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Transport(format!("unexpected save reply: {other:?}"))),
        }
    }

    pub fn delete_role(&self, account: &str, name: &str) -> Result<(), ClientError> {
        match self.request(&Request::DeleteRole {
            account: account.to_string(),
            name: name.to_string(),
        })? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Transport(format!("unexpected delete reply: {other:?}"))),
        }
    }

    pub fn unlock_role(&self, name: &str) -> Result<(), ClientError> {
        match self.request(&Request::UnlockRole {
            name: name.to_string(),
            lock_owner: self.owner_id.clone(),
        })? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Transport(format!("unexpected unlock reply: {other:?}"))),
        }
    }

    /// All ranking boards; the board with ID `n` is at `n - 1`.
    pub fn get_ladder(&self) -> Result<Vec<Vec<LadderEntry>>, ClientError> {
        match self.request(&Request::GetLadder)? {
            Response::Ladder { boards } => Ok(boards),
            other => Err(ClientError::Transport(format!("unexpected ladder reply: {other:?}"))),
        }
    }

    pub fn unlock_all(&self) -> Result<(), ClientError> {
        match self.request(&Request::UnlockAll {
            lock_owner: self.owner_id.clone(),
        })? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Transport(format!("unexpected unlock_all reply: {other:?}"))),
        }
    }
}
