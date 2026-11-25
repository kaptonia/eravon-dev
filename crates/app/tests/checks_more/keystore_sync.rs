use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use super::vault_open;


fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk-gaps-ks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn node(answer: fn(&str) -> Option<String>, log: Arc<Mutex<Vec<String>>>) -> String {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let log = log.clone();
            std::thread::spawn(move || {
                let mut s = s;
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if let Some(i) = text.find("\r\n\r\n") {
                        let len: usize = text[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                        if raw.len() >= i + 4 + len {
                            break text[i + 4..].to_string();
                        }
                    }
                };
                log.lock().expect("log").push(body.clone());
                let method = body.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                let id = body.split("\"id\":").nth(1).and_then(|r| r.split(|c| c == ',' || c == '}').next()).unwrap_or("1").trim().to_string();
                let Some(result) = answer(&method) else { return };
                let reply = format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{result}}}");
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).as_bytes());
            });
        }
    });
    url
}

fn quiet_chain(m: &str) -> Option<String> {
    Some(match m {
        "eth_chainId" => "\"0x7a69\"".into(),
        "eth_blockNumber" => "\"0x64\"".into(),
        "eth_getLogs" => "[]".into(),
        _ => "null".into(),
    })
}

fn from_blocks(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    log.lock()
        .expect("log")
        .iter()
        .filter(|b| b.contains("\"eth_getLogs\""))
        .filter_map(|b| b.split("\"fromBlock\"").nth(1).and_then(|r| r.split('"').nth(1)).map(str::to_string))
        .collect()
}

fn settled(shell: &mut app::shell::Shell, k: app::task::Kind) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while shell.tasks.in_flight(k) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
}



fn with_member(v: &eravon::json::Value, path: &[&str], to: Option<eravon::json::Value>) -> eravon::json::Value {
    use eravon::json::Value;
    let Value::Obj(m) = v else { return v.clone() };
    let mut m = m.clone();
    match path {
        [k] => {
            m.retain(|(x, _)| x != k);
            if let Some(t) = to {
                m.push((k.to_string(), t));
            }
        }
        [k, rest @ ..] => {
            for (x, inner) in m.iter_mut() {
                if x == k {
                    *inner = with_member(inner, rest, to.clone());
                }
            }
        }
        [] => {}
    }
    Value::Obj(m)
}

#[test]
fn a_keystore_whose_p_is_text_or_a_fraction_is_said_as_its_shape() {
    if super::alone_in(module_path!(), "a_keystore_whose_p_is_text_or_a_fraction_is_said_as_its_shape") {
        return;
    }
    use eravon::json::Value;
    let secret = app::key::Secret::take([0x42; 32]).expect("a key");
    let ks = app::keystore::encrypt(&secret, "pw-probe", app::keystore::Params::light(), 1_700_000_000).expect("encrypted");
    let v = eravon::json::parse(&ks.json).expect("json");
    let open = |v: &Value| app::keystore::decrypt(&eravon::json::canon_bytes(v), "pw-probe").err().map(|f| f.said().split(':').next().unwrap_or("").to_string());
    assert_eq!(open(&v), None, "the file as written opens");
    assert_eq!(open(&with_member(&v, &["crypto", "kdfparams", "p"], Some(Value::Str("1".into())))).as_deref(), Some("KEYSTORE_SHAPE"), "p as text");
    let text = String::from_utf8(eravon::json::canon_bytes(&v)).expect("text");
    let at = text.find("\"p\":").expect("p is written") + 4;
    let end = at + text[at..].find(|c: char| !c.is_ascii_digit()).expect("p ends");
    let fraction = format!("{}1.5{}", &text[..at], &text[end..]);
    assert!(fraction.contains("\"p\":1.5"), "{fraction}");
    let said = app::keystore::decrypt(fraction.as_bytes(), "pw-probe").err().map(|f| f.said().split(':').next().unwrap_or("").to_string());
    assert_eq!(said.as_deref(), Some("KEYSTORE_SHAPE"), "p a fraction");
}

#[test]
fn a_write_whose_directory_sync_fails_has_still_renamed_the_file_into_place() {
    if super::alone_in(module_path!(), "a_write_whose_directory_sync_fails_has_still_renamed_the_file_into_place") {
        return;
    }
    let dir = scratch("put-sync");
    app::home::put_at(&dir, "a.json", b"1").expect("lands");
    std::fs::write(dir.join(".staged"), b"3").expect("a staged file");
    eravon_os::pretend_sync_fails_at(Some(dir.clone()));
    let put = app::home::put_at(&dir, "a.json", b"2");
    let over = app::home::rename_over(&dir.join(".staged"), &dir.join("b.json"));
    eravon_os::pretend_sync_fails_at(None);
    assert!(put.is_err() && over.is_err(), "both said not done");
    assert_eq!(std::fs::read(dir.join("a.json")).expect("a.json is in place"), b"2", "put_at: the new bytes are in place");
    assert_eq!(std::fs::read(dir.join("b.json")).expect("b.json is in place"), b"3", "rename_over: the target exists with the staged bytes");
    assert!(!dir.join(".staged").exists(), "rename_over: the staged name is gone");
    let _ = std::fs::remove_dir_all(&dir);
}

