//! Line-oriented TCP protocol handler for Client -> Bishop login & character selection.

use std::io::{BufReader, Write};
use std::net::{IpAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use jx_role::net::read_line_capped;
use jx_role::{normalize_series_sex, starter_role_data, ClientError, RoleSummary};

const MAX_LINE: usize = 4096;

use crate::state::BishopState;

fn format_role_line(r: &RoleSummary) -> String {
    let fac = if r.faction.trim().is_empty() {
        "none".to_string()
    } else {
        r.faction.trim().replace(' ', "_")
    };
    format!(
        "role {} {} {} {} {} {}\n",
        r.name, r.series, r.sex, r.level, r.world, fac
    )
}

fn map_goddess_error(err: ClientError) -> String {
    match err {
        ClientError::Remote { code, .. } => format!("fail {code}\n"),
        ClientError::Transport(e) => {
            eprintln!("bishop: goddess transport error: {e}");
            "fail goddess_offline\n".to_string()
        }
    }
}

fn format_roles_block(roles: &[RoleSummary], tail: &str) -> String {
    let mut out = String::new();
    for r in roles {
        out.push_str(&format_role_line(r));
    }
    out.push_str(tail);
    out
}

fn handle_command(line: &str, account: &mut Option<String>, state: &BishopState, ip: IpAddr) -> String {
    let mut parts = line.split_whitespace();
    let Some(verb) = parts.next() else {
        return "fail empty\n".to_string();
    };

    match verb {
        "ping" => {
            let servers = state.list_servers().len();
            let online = state.total_online();
            format!("ok pong servers={servers} online={online}\n")
        }
        "servers" => {
            let list = state.list_servers();
            let mut out = String::new();
            for s in &list {
                out.push_str(&format!(
                    "server {} {} {}:{} {} {} {}\n",
                    s.id, s.server_id, s.public_host, s.public_port, s.online, s.capacity, s.map_count
                ));
            }
            out.push_str(&format!("ok servers {}\n", list.len()));
            out
        }
        "login" => {
            let (Some(raw_acct), Some(password)) = (parts.next(), parts.next()) else {
                return "fail login <account> <password>\n".to_string();
            };
            if !state.login_allowed(ip) {
                return "fail rate_limited\n".to_string();
            }
            let acct_key = raw_acct.trim().to_ascii_lowercase();
            if acct_key.is_empty()
                || acct_key.len() > 64
                || acct_key.chars().any(|c| c.is_control())
                || password.is_empty()
                || password.len() > 128
            {
                state.record_login(ip, false);
                return "fail invalid_account\n".to_string();
            }
            match state.goddess.auth_account(&acct_key, password) {
                Ok((created, roles)) => {
                    state.record_login(ip, true);
                    println!("bishop: login {acct_key} (created={created}, roles={})", roles.len());
                    let _ = std::io::stdout().flush();
                    *account = Some(acct_key);
                    let tag = if created { "new" } else { "existing" };
                    format_roles_block(&roles, &format!("ok login {tag} {}\n", roles.len()))
                }
                Err(err) => {
                    state.record_login(ip, false);
                    map_goddess_error(err)
                }
            }
        }
        "roles" => {
            let Some(acct) = account.as_deref() else {
                return "fail login_first\n".to_string();
            };
            match state.goddess.get_role_list(acct) {
                Ok(roles) => format_roles_block(&roles, &format!("ok roles {}\n", roles.len())),
                Err(err) => map_goddess_error(err),
            }
        }
        "create" => {
            let Some(acct) = account.as_deref() else {
                return "fail login_first\n".to_string();
            };
            let Some(name) = parts.next() else {
                return "fail invalid_role\n".to_string();
            };
            let trimmed = name.trim();
            let len = trimmed.chars().count();
            if len == 0 || len > 20 || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
                return "fail invalid_role\n".to_string();
            }
            let raw_series: u8 = match parts.next() {
                Some(raw) => match raw.parse::<u8>() {
                    Ok(v) if v <= 4 => v,
                    _ => return "fail invalid_series\n".to_string(),
                },
                None => 1,
            };
            let raw_sex: i32 = match parts.next() {
                Some(raw) => match raw.parse::<i32>() {
                    Ok(v) if v == 0 || v == 1 => v,
                    _ => return "fail invalid_sex\n".to_string(),
                },
                None => 0,
            };
            let world: i32 = match parts.next() {
                Some(raw) => match raw.parse::<i32>() {
                    Ok(v) if v > 0 => v,
                    _ => return "fail invalid_world\n".to_string(),
                },
                None => 53,
            };

            let (series, sex) = normalize_series_sex(raw_series, raw_sex);
            let role = starter_role_data(acct, trimmed, series, sex, world);
            let summary = role.summary();
            if let Err(err) = state.goddess.create_role(role) {
                return map_goddess_error(err);
            }
            println!("bishop: create {trimmed} acct={acct} series={series} sex={sex} world={world}");
            let _ = std::io::stdout().flush();
            let roles = state
                .goddess
                .get_role_list(acct)
                .unwrap_or_else(|_| vec![summary]);
            format_roles_block(&roles, &format!("ok create {trimmed}\n"))
        }
        "delete" => {
            let Some(acct) = account.as_deref() else {
                return "fail login_first\n".to_string();
            };
            let Some(name) = parts.next() else {
                return "fail not_found\n".to_string();
            };
            if let Err(err) = state.goddess.delete_role(acct, name) {
                return map_goddess_error(err);
            }
            println!("bishop: delete {name} acct={acct}");
            let _ = std::io::stdout().flush();
            let roles = state.goddess.get_role_list(acct).unwrap_or_default();
            format_roles_block(&roles, &format!("ok delete {name}\n"))
        }
        "select" | "enter" => {
            let Some(acct) = account.as_deref() else {
                return "fail login_first\n".to_string();
            };
            let Some(name) = parts.next() else {
                return "fail not_found\n".to_string();
            };
            let roles = match state.goddess.get_role_list(acct) {
                Ok(list) => list,
                Err(err) => return map_goddess_error(err),
            };
            let Some(role) = roles.into_iter().find(|r| r.name == name) else {
                return "fail not_found\n".to_string();
            };
            match state.request_handoff(acct, &role.name, role.world) {
                Ok((gs_addr, token)) => {
                    println!("bishop: handoff {acct}/{} (world {}) -> {gs_addr}", role.name, role.world);
                    let _ = std::io::stdout().flush();
                    format!(
                        "handoff {gs_addr} {token} {}\nok select {}\n",
                        role.name, role.name
                    )
                }
                Err(code) => format!("fail {code}\n"),
            }
        }
        "quit" => "bye\n".to_string(),
        _ => "fail unknown\n".to_string(),
    }
}

pub fn serve_client(stream: TcpStream, state: Arc<BishopState>, peer: IpAddr) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut account: Option<String> = None;

    loop {
        let Some(line) = read_line_capped(&mut reader, MAX_LINE)? else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = handle_command(trimmed, &mut account, &state, peer);
        writer.write_all(reply.as_bytes())?;
        writer.flush()?;
        if reply == "bye\n" {
            break;
        }
    }
    Ok(())
}
