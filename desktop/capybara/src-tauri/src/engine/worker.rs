#[cfg(test)]
use super::startup_diagnostics::{CoreLogTail, ProbeTrace};
use super::{cmd, Controller, ExpectedConfig, Launch};
use crate::{
    account::Fault,
    proxy,
    tun::{classify_core_line, TunFaultKind},
};
use serde::Deserialize;
use serde_json::json;
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc, Arc, Mutex, OnceLock,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub(super) struct WorkerHandle {
    #[cfg(not(test))]
    child: std::process::Child,
    #[cfg(not(test))]
    input: std::process::ChildStdin,
    #[cfg(test)]
    thread: Option<JoinHandle<i32>>,
    #[cfg(test)]
    input: io::PipeWriter,
}

impl WorkerHandle {
    pub(super) fn spawn(launch: &Launch) -> Result<(Self, impl Read + Send + 'static), Fault> {
        let message = serde_json::to_string(launch).map_err(|_| "无法初始化连接")?;
        #[cfg(not(test))]
        let (mut worker, stdout) = {
            let mut child = cmd(std::env::current_exe().map_err(|_| "无法定位桌面程序")?)
                .arg("--capybara-engine")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| "无法启动连接管理进程")?;
            let input = child.stdin.take().expect("piped worker stdin");
            let stdout = child.stdout.take().expect("piped worker stdout");
            (Self { child, input }, stdout)
        };
        #[cfg(test)]
        let (mut worker, stdout) = {
            let (stdin, input) = io::pipe().map_err(|_| "无法连接管理进程")?;
            let (stdout, output) = io::pipe().map_err(|_| "无法读取连接状态")?;
            let thread = thread::spawn(move || worker_io(stdin, output));
            (
                Self {
                    thread: Some(thread),
                    input,
                },
                stdout,
            )
        };
        writeln!(worker.input, "{message}").map_err(|_| "无法初始化连接进程")?;
        Ok((worker, stdout))
    }

    pub(super) fn alive(&mut self) -> bool {
        #[cfg(not(test))]
        {
            matches!(self.child.try_wait(), Ok(None))
        }
        #[cfg(test)]
        {
            self.thread
                .as_ref()
                .is_some_and(|worker| !worker.is_finished())
        }
    }

    pub(super) fn stop(&mut self) -> Result<(), String> {
        let _ = writeln!(self.input, "stop");
        #[cfg(not(test))]
        let success = self.child.wait().map_err(|_| "无法停止连接进程")?.success();
        #[cfg(test)]
        let success = self
            .thread
            .take()
            .map(|worker| worker.join())
            .transpose()
            .map_err(|_| "无法停止连接进程")?
            .is_none_or(|code| code == 0);
        if success {
            Ok(())
        } else {
            Err("连接已停止，但代理恢复未完成，请重启应用修复".into())
        }
    }
}
impl Drop for WorkerHandle {
    fn drop(&mut self) {
        let _ = writeln!(self.input, "stop");
    }
}

pub(super) fn read_ready(stdout: impl Read) -> Result<(), Fault> {
    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        ready: bool,
        tun_fault: Option<TunFaultKind>,
        error: Option<String>,
    }
    let mut line = String::new();
    BufReader::new(stdout.take(8192))
        .read_line(&mut line)
        .map_err(|_| "无法读取内核状态")?;
    let reply: Reply =
        serde_json::from_str(&line).map_err(|_| "内核启动失败，请检查系统代理权限或防火墙")?;
    if let Some(kind) = reply.tun_fault {
        return Err(kind.fault());
    }
    if reply.ready {
        return Ok(());
    }
    Err(Fault::local(
        reply
            .error
            .as_deref()
            .unwrap_or("内核启动失败，请检查网络和系统代理权限"),
    ))
}

const MAX_LINE_BYTES: usize = 2048;
struct LogDrainer {
    prefix: Arc<Mutex<Vec<u8>>>,
    thread: JoinHandle<()>,
    #[cfg(test)]
    recent: Arc<Mutex<CoreLogTail>>,
}

fn spawn_tun_log_drainer(
    mut reader: impl Read + Send + 'static,
    fault: Arc<OnceLock<TunFaultKind>>,
    inspecting: Arc<AtomicBool>,
) -> LogDrainer {
    let prefix = Arc::new(Mutex::new(Vec::with_capacity(MAX_LINE_BYTES)));
    let partial = prefix.clone();
    #[cfg(test)]
    let recent = Arc::new(Mutex::new(CoreLogTail::default()));
    #[cfg(test)]
    let tail = recent.clone();
    let thread = thread::spawn(move || {
        let mut bytes = [0u8; 4096];
        let mut truncated = false;
        let active = || inspecting.load(Relaxed) && fault.get().is_none();
        let inspect = |line: &[u8]| {
            if active() {
                let text = String::from_utf8_lossy(line);
                let kind = classify_core_line(&text);
                #[cfg(test)]
                tail.lock().unwrap().record(&text, kind);
                if let Some(kind) = kind {
                    let _ = fault.set(kind);
                }
            }
        };
        loop {
            let count = match reader.read(&mut bytes) {
                Ok(n) => n,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            if count == 0 {
                if active() {
                    inspect(&partial.lock().unwrap());
                }
                break;
            }
            // Leave both pipes open and drain them until EOF, including after a fault or readiness.
            if !active() {
                continue;
            }
            let mut line = partial.lock().unwrap();
            for part in bytes[..count].split_inclusive(|&b| b == b'\n') {
                if !active() {
                    break;
                }
                let end = part.last() == Some(&b'\n');
                if !truncated {
                    let content = &part[..part.len() - usize::from(end)];
                    let take = content.len().min(MAX_LINE_BYTES - line.len());
                    line.extend_from_slice(&content[..take]);
                    truncated = line.len() == MAX_LINE_BYTES;
                    if end || truncated {
                        inspect(&line);
                        line.clear();
                    }
                }
                if end {
                    truncated = false;
                }
            }
        }
    });
    LogDrainer {
        prefix,
        thread,
        #[cfg(test)]
        recent,
    }
}

fn core_command(launch: &Launch) -> Command {
    #[cfg(target_os = "macos")]
    if launch.tun {
        let mut wrapper = cmd("/usr/bin/ruby");
        wrapper
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .args([
                "--disable-gems",
                "-e",
                include_str!("../tun-macos.rb"),
                "--",
            ])
            .arg(&launch.binary);
        return wrapper;
    }
    cmd(&launch.binary)
}

struct RuntimeFile(PathBuf);
impl Drop for RuntimeFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn worker_main() -> i32 {
    worker_io(io::stdin(), io::stdout())
}
fn worker_io(input: impl Read + Send + 'static, output: impl Write) -> i32 {
    worker_io_with(input, output, core_command)
}
fn worker_io_with(
    input: impl Read + Send + 'static,
    mut output: impl Write,
    command: impl FnOnce(&Launch) -> Command,
) -> i32 {
    let mut stdin = BufReader::new(input);
    let mut line = String::new();
    if Read::by_ref(&mut stdin)
        .take(128 * 1024)
        .read_line(&mut line)
        .is_err()
    {
        return 1;
    }
    let Ok(launch) = serde_json::from_str::<Launch>(&line) else {
        return 1;
    };
    #[cfg(test)]
    let mut trace = ProbeTrace::new();
    match run_core(
        command(&launch),
        launch,
        stdin,
        &mut output,
        #[cfg(test)]
        &mut trace,
    ) {
        Ok(()) => 0,
        Err(error) => {
            #[cfg(test)]
            trace.report(&error.code);
            let mut reply = json!({"error":error.message});
            if let Some(kind) = TunFaultKind::from_fault_code(&error.code) {
                reply["tun_fault"] = json!(kind);
            }
            let _ = writeln!(output, "{reply}");
            1
        }
    }
}

fn run_core(
    mut command: Command,
    launch: Launch,
    mut stdin: impl Read + Send + 'static,
    output: &mut impl Write,
    #[cfg(test)] trace: &mut ProbeTrace,
) -> Result<(), Fault> {
    let file = RuntimeFile(launch.dir.join("runtime.yaml"));
    let expected = ExpectedConfig::from_yaml(
        &std::fs::read_to_string(&file.0).map_err(|_| "无法读取内核启动配置")?,
    )?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "连接进程异常")?;
    let io = || {
        if launch.tun {
            Stdio::piped()
        } else {
            Stdio::null()
        }
    };
    let mut core = command
        .arg("-d")
        .arg(&launch.dir)
        .arg("-f")
        .arg(&file.0)
        .stdin(Stdio::null())
        .stdout(io())
        .stderr(io())
        .spawn()
        .map_err(|_| "未找到代理内核，请重新安装完整客户端")?;
    let fault = Arc::new(OnceLock::new());
    let inspecting = Arc::new(AtomicBool::new(true));
    let drainers = [
        core.stdout
            .take()
            .map(|r| spawn_tun_log_drainer(r, fault.clone(), inspecting.clone())),
        core.stderr
            .take()
            .map(|r| spawn_tun_log_drainer(r, fault.clone(), inspecting.clone())),
    ];
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // A stop message or EOF (including parent process death) ends this session.
        let _ = stdin.read(&mut [0]);
        let _ = tx.send(());
    });
    let controller = Controller {
        port: launch.port,
        api: launch.api,
        secret: launch.secret,
    };
    let startup_seconds = if cfg!(target_os = "macos") && launch.tun {
        150
    } else if cfg!(windows) && launch.tun {
        // Mihomo v1.19.33 can make three slow tun.New attempts. A Wintun 0.14.1
        // device-interface wait alone can consume 15 s in each attempt.
        60
    } else {
        35
    };
    let ready = runtime.block_on(controller.wait_ready(
        &expected,
        Duration::from_secs(startup_seconds),
        || {
            if rx.try_recv().is_ok() {
                return Err("连接已取消".into());
            }
            if let Some(kind) = fault.get() {
                return Err(kind.fault());
            }
            match core.try_wait() {
                Ok(None) => Ok(()),
                status if launch.tun => {
                    // A child can exit before its last buffered stderr/stdout reaches a reader.
                    if drainers
                        .iter()
                        .flatten()
                        .any(|drainer| !drainer.thread.is_finished())
                    {
                        thread::sleep(Duration::from_millis(45));
                    }
                    let denied = cfg!(target_os = "macos")
                        && status.ok().flatten().and_then(|s| s.code()) == Some(77);
                    Err(fault
                        .get()
                        .copied()
                        .unwrap_or(if denied {
                            TunFaultKind::PermissionDenied
                        } else {
                            TunFaultKind::CoreExited
                        })
                        .fault())
                }
                _ => Err("内核未能加载配置，请检查线路配置或重新连接".into()),
            }
        },
        #[cfg(test)]
        trace,
    ));
    inspecting.store(false, Relaxed);
    for drainer in drainers.iter().flatten() {
        // Release even a partial line held by a reader blocked waiting for its next byte.
        *drainer.prefix.lock().unwrap() = Vec::new();
    }
    #[cfg(not(test))]
    drop(drainers);
    let ready = match ready {
        Err(e) if TunFaultKind::from_fault_code(&e.code).is_some() => {
            Err(fault.get().map(|kind| kind.fault()).unwrap_or(e))
        }
        Ok(()) if launch.tun => match fault.get() {
            Some(kind) => Err(kind.fault()),
            None => runtime.block_on(controller.verify_tun(true)).map_err(|_| {
                fault
                    .get()
                    .copied()
                    .unwrap_or(TunFaultKind::ListenFailed)
                    .fault()
            }),
        },
        other => other,
    };
    let started = ready.is_ok();
    let result = ready.and_then(|()| {
        writeln!(output, "{}", json!({"ready":true}))
            .and_then(|()| output.flush())
            .map_err(|_| "连接已取消")?;
        while rx.recv_timeout(Duration::from_millis(500)) == Err(mpsc::RecvTimeoutError::Timeout)
            && matches!(core.try_wait(), Ok(None))
        {}
        Ok(())
    });
    let recovery = proxy::recover(&launch.dir);
    if launch.tun && matches!(core.try_wait(), Ok(None)) {
        // During failed startup even the controller may be wedged. Limit best-effort cleanup.
        let timeout = if started {
            Duration::from_secs(3)
        } else {
            Duration::from_millis(200)
        };
        runtime.block_on(async {
            let _ = tokio::time::timeout(
                timeout,
                controller.call(
                    reqwest::Method::PATCH,
                    "/configs",
                    Some(json!({"tun":{"enable":false}})),
                ),
            )
            .await;
        });
    }
    let _ = core.kill();
    let _ = core.wait();
    let result = recovery
        .map_err(|_| Fault::local("代理恢复失败，请重启应用修复"))
        .and(result);
    #[cfg(test)]
    if result.is_err() {
        for (stream, drainer) in ["stdout", "stderr"].into_iter().zip(&drainers) {
            if let Some(drainer) = drainer {
                drainer.recent.lock().unwrap().report(stream);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{port, port_fn, runtime_config, tests::TempDir};
    use crate::routing::RoutingSettings;
    use std::time::Instant;

    fn failed_launch(script: &str) -> (Vec<u8>, Duration) {
        let dir = TempDir::new();
        let port = port().unwrap();
        let launch = Launch {
            dir: dir.0.clone(),
            tun: true,
            binary: PathBuf::new(),
            port,
            api: port_fn(port).unwrap(),
            secret: "xyz".into(),
        };
        let raw = "proxies: [{name: one, type: direct}]\nproxy-groups: []\nrules: ['MATCH,one']";
        let config = runtime_config(
            raw,
            port,
            launch.api,
            &launch.secret,
            &RoutingSettings::default(),
            true,
        )
        .unwrap();
        let path = dir.0.join("runtime.yaml");
        crate::private_write(&path, config.as_bytes()).unwrap();
        let (stdin, mut input) = io::pipe().unwrap();
        writeln!(input, "{}", serde_json::to_string(&launch).unwrap()).unwrap();
        let mut reply = Vec::new();
        let start = Instant::now();
        // Substitute only the child command so this also exercises the worker on an unprivileged Mac.
        let code = worker_io_with(stdin, &mut reply, |_| {
            let mut command = cmd(if cfg!(windows) { "python" } else { "python3" });
            command.args(["-I", "-S", "-c", script]);
            command
        });
        let elapsed = start.elapsed();
        drop(input);
        assert_eq!(code, 1);
        assert!(
            !path.exists(),
            "failed startup must remove the private config before replying"
        );
        (reply, elapsed)
    }

    #[test]
    fn tun_startup_fails_fast_and_sanitizes_core_listen_error() {
        let (reply, elapsed) = failed_launch("import sys,time; print('Start TUN listening error: secret=xyz WintunCreateAdapter already exists',file=sys.stderr,flush=True); time.sleep(5)");
        assert!(
            elapsed < Duration::from_millis(1500),
            "failure took {elapsed:?}"
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&reply).unwrap(),
            json!({"tun_fault":"adapter_or_port_conflict", "error":TunFaultKind::AdapterOrPortConflict.message()})
        );
        assert!(!String::from_utf8_lossy(&reply).contains("secret=xyz"));
        let fault = read_ready(reply.as_slice()).unwrap_err();
        assert_eq!(fault.code, "TUN_ADAPTER_OR_PORT_CONFLICT");
        assert_eq!(fault.message, TunFaultKind::AdapterOrPortConflict.message());
    }

    #[test]
    fn tun_exit_prefers_unterminated_stdout_error_then_uses_status() {
        let (reply, _) = failed_launch("import sys; sys.stdout.write('Start TUN listening error: WinTun driver signature'); sys.exit(77)");
        assert_eq!(
            read_ready(reply.as_slice()).unwrap_err().code,
            TunFaultKind::DriverOrDeviceUnavailable.code()
        );
        let (reply, _) = failed_launch("import sys; sys.exit(77)");
        let expected = if cfg!(target_os = "macos") {
            TunFaultKind::PermissionDenied
        } else {
            TunFaultKind::CoreExited
        };
        assert_eq!(
            read_ready(reply.as_slice()).unwrap_err().code,
            expected.code()
        );
    }

    #[test]
    fn tun_log_drainer_handles_unbounded_long_lines_after_ready() {
        const SIZE: usize = 320 * 1024;
        let long = vec![b'x'; SIZE];
        // An overlong startup line is classified from its prefix without waiting for LF/EOF.
        let (reader, mut writer) = io::pipe().unwrap();
        let fault = Arc::new(OnceLock::new());
        let inspecting = Arc::new(AtomicBool::new(true));
        let drainer = spawn_tun_log_drainer(reader, fault.clone(), inspecting.clone());
        writer
            .write_all(b"Start TUN listening error: already exists\t")
            .unwrap();
        writer.write_all(&long).unwrap();
        assert_eq!(fault.get(), Some(&TunFaultKind::AdapterOrPortConflict));
        drop(writer);
        drainer.thread.join().unwrap();

        // No fault up to readiness: oversized startup suffixes and all post-ready output are ignored.
        let (reader, mut writer) = io::pipe().unwrap();
        let fault = Arc::new(OnceLock::new());
        let drainer = spawn_tun_log_drainer(reader, fault.clone(), inspecting.clone());
        writer.write_all(&long).unwrap();
        writer
            .write_all(b"Start TUN listening error: denied\n")
            .unwrap();
        writer.write_all(&long).unwrap();
        inspecting.store(false, Relaxed);
        writer
            .write_all(b"\nStart TUN listening error: driver\n")
            .unwrap();
        writer.write_all(&long).unwrap();
        drop(writer);
        drainer.thread.join().unwrap();
        assert!(fault.get().is_none());
    }
}
