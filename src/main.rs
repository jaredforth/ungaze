use std::{env, fs, io::Write, process::{exit, Command}};

const HOSTS: &str = "/etc/hosts";
const BEGIN: &str = "# BEGIN ungaze";
const END: &str = "# END ungaze";
const LIST: &str = "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts";

/// Remove our managed block (if any) from a hosts file.
fn strip(hosts: &str) -> String {
    let (mut out, mut skip) = (String::new(), false);
    for l in hosts.lines() {
        match l {
            BEGIN => skip = true,
            END => skip = false,
            _ if !skip => { out.push_str(l); out.push('\n'); }
            _ => {}
        }
    }
    out
}

/// Turn an upstream hosts list into `0.0.0.0 domain` lines.
fn entries(list: &str) -> String {
    list.lines()
        .filter_map(|l| l.strip_prefix("0.0.0.0 "))
        .map(|d| d.split('#').next().unwrap().trim())
        .filter(|d| !d.is_empty() && *d != "0.0.0.0")
        .map(|d| format!("0.0.0.0 {d}\n"))
        .collect()
}

fn run(cmd: &str, args: &[&str]) -> Vec<u8> {
    let o = Command::new(cmd).args(args).output().unwrap_or_else(|e| die(&format!("{cmd}: {e}")));
    if !o.status.success() { die(&format!("{cmd} failed")); }
    o.stdout
}

fn die(m: &str) -> ! { eprintln!("error: {m}"); exit(1) }

fn write(s: &str) {
    let e = |e: std::io::Error| die(&format!("{HOSTS}: {e} (run with sudo)"));
    // only `remove` rewrites the file; keep a one-time backup of the original, never overwritten
    let bak = format!("{HOSTS}.ungaze.bak");
    if !std::path::Path::new(&bak).exists() { fs::copy(HOSTS, &bak).map_err(e).ok(); }
    // write a temp file and rename over it, so a failure never leaves a half-written hosts file
    let tmp = format!("{HOSTS}.ungaze.tmp");
    fs::write(&tmp, s).unwrap_or_else(|x| e(x));
    fs::set_permissions(&tmp, fs::metadata(HOSTS).unwrap().permissions()).unwrap_or_else(|x| e(x));
    fs::rename(&tmp, HOSTS).unwrap_or_else(|x| e(x));
    // best-effort DNS cache flush (macOS)
    let _ = Command::new("dscacheutil").arg("-flushcache").status();
}

fn main() {
    let cur = fs::read_to_string(HOSTS).unwrap_or_else(|e| die(&format!("{HOSTS}: {e}")));
    match env::args().nth(1).as_deref() {
        Some("apply") => {
            let list = String::from_utf8_lossy(&run("curl", &["-fsSL", LIST])).into_owned();
            let e = entries(&list);
            if e.is_empty() { die("downloaded list was empty"); }
            if cur.lines().any(|l| l == BEGIN) { die("already applied; run `ungaze remove` first to refresh"); }
            // append only: existing content is never rewritten
            let mut f = fs::OpenOptions::new().append(true).open(HOSTS)
                .unwrap_or_else(|x| die(&format!("{HOSTS}: {x} (run with sudo)")));
            let nl = if cur.ends_with('\n') || cur.is_empty() { "" } else { "\n" };
            f.write_all(format!("{nl}{BEGIN}\n{e}{END}\n").as_bytes()).unwrap_or_else(|x| die(&x.to_string()));
            let _ = Command::new("dscacheutil").arg("-flushcache").status();
            println!("blocked {} domains", e.lines().count());
        }
        Some("remove") => { write(&strip(&cur)); println!("removed"); }
        Some("status") => {
            let n = cur.lines().skip_while(|l| *l != BEGIN).skip(1).take_while(|l| *l != END).count();
            println!("{n} domains blocked");
        }
        _ => die("usage: ungaze <apply|remove|status>  (apply/remove need sudo)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let base = "127.0.0.1 localhost\n";
        let e = entries("# c\n0.0.0.0 0.0.0.0\n0.0.0.0 bad.com # x\n127.0.0.1 localhost\n");
        assert_eq!(e, "0.0.0.0 bad.com\n");
        let with = format!("{base}{BEGIN}\n{e}{END}\n");
        assert_eq!(strip(&with), base);
        assert_eq!(strip(base), base);
    }
}
