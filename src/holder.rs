//! Which program holds the receiver when it's busy, and closing it on request.
//!
//! Linux only: a process that has the receiver's usbfs node (`/dev/bus/usb/BBB/DDD`) open shows it
//! in `/proc/<pid>/fd`. Only processes of the same user are visible, which are also the only ones
//! HollyMic may signal; a bridge started with sudo stays unnamed and has to be stopped by hand.

use std::path::Path;

use serde::Serialize;

/// A process that has the receiver open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Holder {
    pub pid: u32,
    /// What to call it in the window: "the hollyland-web-ui bridge", "another HollyMic" or its command name.
    pub name: String,
}

/// The process (other than this one) holding the receiver open, if one is visible.
#[cfg(target_os = "linux")]
pub fn find() -> Option<Holder> {
    let (info, _) = crate::usb::find().ok()??;
    let node = format!("/dev/bus/usb/{:03}/{:03}", info.busnum(), info.device_address());
    find_in(Path::new("/proc"), Path::new(&node), std::process::id())
}

#[cfg(not(target_os = "linux"))]
pub fn find() -> Option<Holder> {
    None
}

/// Scan `proc` for a process other than `own_pid` with `node` open.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn find_in(proc: &Path, node: &Path, own_pid: u32) -> Option<Holder> {
    let mut pids: Vec<u32> =
        std::fs::read_dir(proc).ok()?.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect();
    pids.sort_unstable();
    pids.into_iter()
        .filter(|&pid| pid != own_pid)
        .find(|&pid| has_open(proc, pid, node))
        .map(|pid| Holder { pid, name: describe(proc, pid) })
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn has_open(proc: &Path, pid: u32, node: &Path) -> bool {
    let Ok(fds) = std::fs::read_dir(proc.join(pid.to_string()).join("fd")) else { return false };
    fds.flatten().any(|fd| std::fs::read_link(fd.path()).is_ok_and(|target| target == node))
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn describe(proc: &Path, pid: u32) -> String {
    let raw = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
    let args: Vec<String> =
        raw.split(|&b| b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect();
    name_for(&args)
}

/// A friendly name from a process's command line.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn name_for(args: &[String]) -> String {
    let base = |a: &str| a.rsplit('/').next().unwrap_or(a).to_string();
    let joined = args.join(" ");
    if args.first().is_some_and(|a| base(a) == "hollymic") {
        "another HollyMic".into()
    } else if joined.contains("hollyland-web-ui") || args.iter().any(|a| base(a).starts_with("bridge.")) {
        // npx hollyland-web-ui runs cli/dist/bridge.mjs, npm run bridge runs scripts/bridge.ts.
        "the hollyland-web-ui bridge".into()
    } else {
        args.first().map(|a| base(a)).filter(|b| !b.is_empty()).unwrap_or_else(|| "an unknown program".into())
    }
}

/// Ask the holder to quit (SIGTERM), so it can hand the receiver back cleanly.
#[cfg(unix)]
pub fn close(pid: u32) -> anyhow::Result<()> {
    use anyhow::{Context, bail};
    let status = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .context("running kill")?;
    if !status.success() {
        bail!("couldn't close process {pid}: it may have exited already, or it runs as another user (sudo)");
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn close(_pid: u32) -> anyhow::Result<()> {
    anyhow::bail!("closing another program isn't supported on this system")
}

/// Is the process still running?
pub fn alive(pid: u32) -> bool {
    Path::new("/proc").join(pid.to_string()).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split(' ').map(String::from).collect()
    }

    #[test]
    fn names() {
        let bridge = "/home/rj/.nvm/versions/node/v24/bin/node /x/hollyland-web-ui/cli/dist/bridge.mjs --embedded";
        assert_eq!(name_for(&args(bridge)), "the hollyland-web-ui bridge");
        let tsx = "node /x/node_modules/.bin/tsx scripts/bridge.ts --port 47321";
        assert_eq!(name_for(&args(tsx)), "the hollyland-web-ui bridge");
        assert_eq!(name_for(&args("/home/rj/.local/bin/hollymic --autostart")), "another HollyMic");
        assert_eq!(name_for(&args("/usr/bin/fwupd")), "fwupd");
        assert_eq!(name_for(&[]), "an unknown program");
    }

    #[cfg(unix)]
    #[test]
    fn finds_the_process_with_the_node_open() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("hollymic-holder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let node = Path::new("/dev/bus/usb/003/009");
        let add = |pid: u32, cmdline: &str, target: &str| {
            let fd = root.join(pid.to_string()).join("fd");
            std::fs::create_dir_all(&fd).unwrap();
            std::fs::write(root.join(pid.to_string()).join("cmdline"), cmdline.replace(' ', "\0")).unwrap();
            symlink(target, fd.join("7")).unwrap();
        };
        add(10, "/usr/bin/bash", "/dev/pts/1");
        add(20, "/home/rj/.local/bin/hollymic --show", "/dev/bus/usb/003/009");
        add(30, "node /x/cli/dist/bridge.mjs --embedded", "/dev/bus/usb/003/009");
        std::fs::create_dir_all(root.join("self")).unwrap();

        // The lowest pid other than our own wins; our own is skipped.
        assert_eq!(find_in(&root, node, 99), Some(Holder { pid: 20, name: "another HollyMic".into() }));
        assert_eq!(find_in(&root, node, 20), Some(Holder { pid: 30, name: "the hollyland-web-ui bridge".into() }));
        assert_eq!(find_in(&root, Path::new("/dev/bus/usb/001/001"), 99), None);
        assert_eq!(find_in(&root.join("missing"), node, 99), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
