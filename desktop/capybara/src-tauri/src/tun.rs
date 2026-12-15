use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureMode {
    #[default]
    System,
    Tun,
}

impl CaptureMode {
    pub fn load(dir: &Path) -> Self {
        std::fs::read(dir.join("capture.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }

    pub fn save(self, dir: &Path) -> Result<(), String> {
        crate::private_write(
            &dir.join("capture.json"),
            &serde_json::to_vec(&self).unwrap(),
        )
    }
}

pub fn permission_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "本机 TUN 未开启。请允许 macOS 的网络设置授权，若已有 VPN 占用路由，请先断开再试。"
    } else if cfg!(windows) {
        if is_elevated() == Some(true) {
            "本机 TUN 未开启。请检查其他 VPN 是否占用网卡或安全软件是否拦截，也可改用系统代理。"
        } else {
            TunFaultKind::ElevationRequired.message()
        }
    } else {
        "本机 TUN 未开启。请确认 /dev/net/tun 可用，并由管理员为已安装的 mihomo 内核授予 CAP_NET_ADMIN 权限。"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunFaultKind {
    ElevationRequired,
    PermissionDenied,
    DriverOrDeviceUnavailable,
    AdapterOrPortConflict,
    StartupTimeout,
    CoreExited,
    ListenFailed,
}

impl TunFaultKind {
    const ALL: [Self; 7] = [
        Self::ElevationRequired,
        Self::PermissionDenied,
        Self::DriverOrDeviceUnavailable,
        Self::AdapterOrPortConflict,
        Self::StartupTimeout,
        Self::CoreExited,
        Self::ListenFailed,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::ElevationRequired => "TUN_ELEVATION_REQUIRED",
            Self::PermissionDenied => "TUN_PERMISSION_DENIED",
            Self::DriverOrDeviceUnavailable => "TUN_DRIVER_OR_DEVICE_UNAVAILABLE",
            Self::AdapterOrPortConflict => "TUN_ADAPTER_OR_PORT_CONFLICT",
            Self::StartupTimeout => "TUN_STARTUP_TIMEOUT",
            Self::CoreExited => "TUN_CORE_EXITED",
            Self::ListenFailed => "TUN_LISTEN_FAILED",
        }
    }

    pub fn from_fault_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::ElevationRequired => {
                "本机 TUN 需要管理员权限。请点击“以管理员身份重启”，允许系统授权后再连接。"
            }
            Self::PermissionDenied if cfg!(windows) => {
                if is_elevated() == Some(false) {
                    Self::ElevationRequired.message()
                } else {
                    "本机 TUN 权限受限，请检查安全软件或系统策略限制，也可改用系统代理。"
                }
            }
            Self::PermissionDenied => permission_hint(),
            Self::DriverOrDeviceUnavailable if cfg!(windows) => {
                "本机 TUN 网卡驱动未能加载，可能被安全软件拦截，请放行客户端或改用系统代理。"
            }
            Self::DriverOrDeviceUnavailable if cfg!(target_os = "macos") => {
                "本机 TUN 虚拟网卡初始化失败，请断开其他 VPN 后重试。"
            }
            Self::DriverOrDeviceUnavailable => {
                "本机 TUN 设备不可用，请确认 /dev/net/tun 已启用并授予 CAP_NET_ADMIN 权限。"
            }
            Self::AdapterOrPortConflict => {
                "本机 TUN 网卡或端口被占用。请先关闭其他 VPN、加速器或代理软件后再连接。"
            }
            Self::StartupTimeout if cfg!(target_os = "macos") => {
                "本机 TUN 等待系统授权或启动超时，请重试并在弹窗中确认授权。"
            }
            Self::StartupTimeout => {
                "本机 TUN 网卡启动超时，请检查安全软件拦截或其他 VPN 占用，也可改用系统代理。"
            }
            Self::CoreExited => {
                "本机 TUN 启动未完成，连接组件已退出，请检查系统授权或安全软件后重试。"
            }
            Self::ListenFailed => {
                "本机 TUN 启动失败，请检查其他 VPN 网卡占用或安全软件拦截，也可先使用系统代理。"
            }
        }
    }

    pub fn fault(self) -> crate::account::Fault {
        crate::account::Fault {
            code: self.code().into(),
            message: self.message().into(),
        }
    }
}

pub fn classify_core_line(line: &str) -> Option<TunFaultKind> {
    let lower = line.to_ascii_lowercase();
    if !lower.contains("start tun listening error") {
        return None;
    }
    let contains = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    Some(
        if contains(&[
            "access is denied",
            "permission denied",
            "operation not permitted",
            "administrator",
            "elevat",
            "privilege",
            "cap_net_admin",
            "eperm",
            "eacces",
        ]) {
            TunFaultKind::PermissionDenied
        } else if contains(&[
            "already exists",
            "file exists",
            "address already in use",
            "only one usage of each socket address",
            "resource busy",
            "conflict",
            "object already exists",
        ]) {
            TunFaultKind::AdapterOrPortConflict
        } else if contains(&[
            "wintun",
            "driver",
            "load library",
            "dll",
            "signature",
            "image hash",
            "/dev/net/tun",
            "no such device",
            "no such file",
            "createadapter",
        ]) {
            TunFaultKind::DriverOrDeviceUnavailable
        } else {
            TunFaultKind::ListenFailed
        },
    )
}

#[cfg(not(windows))]
pub fn is_elevated() -> Option<bool> {
    None
}

#[cfg(windows)]
pub fn is_elevated() -> Option<bool> {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY},
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };
    let mut token = std::ptr::null_mut();
    let mut elevation = TOKEN_ELEVATION::default();
    let mut length = 0;
    // The token is owned only on success. GetCurrentProcess returns a borrowed pseudo-handle.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut elevation).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut length,
        );
        CloseHandle(token);
        (ok != 0).then_some(elevation.TokenIsElevated != 0)
    }
}

#[cfg(any(windows, test))]
pub fn parse_wait_exit_pid(args: &[String], self_pid: u32) -> Option<u32> {
    let [_, flag, pid] = args else {
        return None;
    };
    if flag != "--capybara-wait-exit" || !pid.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    pid.parse::<u32>()
        .ok()
        .filter(|pid| *pid != 0 && *pid != self_pid)
}

pub fn wait_for_previous_exit_from_args() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
        };
        let args: Vec<_> = std::env::args_os()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        if let Some(pid) = parse_wait_exit_pid(&args, std::process::id()) {
            unsafe {
                let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
                if !handle.is_null() {
                    WaitForSingleObject(handle, 15_000);
                    CloseHandle(handle);
                }
            }
        }
    }
}

#[cfg(windows)]
pub enum ElevateError {
    Cancelled,
    Failed,
}

#[cfg(windows)]
pub fn spawn_elevated_self(current_pid: u32) -> Result<(), ElevateError> {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED},
        UI::{
            Shell::{
                ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    };
    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain([0]).collect()
    }
    let exe = std::env::current_exe().map_err(|_| ElevateError::Failed)?;
    let directory = wide(exe.parent().ok_or(ElevateError::Failed)?.as_os_str());
    let file = wide(exe.as_os_str());
    let parameters = wide(OsStr::new(&format!("--capybara-wait-exit {current_pid}")));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: windows_sys::w!("runas"),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        lpDirectory: directory.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // The UTF-16 buffers outlive this synchronous call. Only the returned process handle is ours.
    unsafe {
        if ShellExecuteExW(&mut info) == 0 {
            return Err(if GetLastError() == ERROR_CANCELLED {
                ElevateError::Cancelled
            } else {
                ElevateError::Failed
            });
        }
        if !info.hProcess.is_null() {
            CloseHandle(info.hProcess);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_exit_arg_parser_rejects_malformed_or_self_pid() {
        let parse = |args: &[&str]| {
            parse_wait_exit_pid(&args.iter().map(|s| (*s).into()).collect::<Vec<_>>(), 42)
        };
        let flag = "--capybara-wait-exit";
        assert_eq!(parse(&["app", flag, "00017"]), Some(17));
        assert_eq!(parse(&["app", flag, "4294967295"]), Some(u32::MAX));
        for args in [
            &[][..],
            &[flag, "17"],
            &["app"],
            &["app", flag],
            &["app", "--other", "17"],
            &["app", flag, "17", "extra"],
        ] {
            assert_eq!(parse(args), None);
        }
        for value in [
            "",
            "0",
            "42",
            "4294967296",
            "-1",
            "+1",
            " 1",
            "1 ",
            "1\n",
            "１２",
            "abc",
            "3.1",
        ] {
            assert_eq!(parse(&["app", flag, value]), None, "{value:?}");
        }
    }

    #[test]
    fn classify_core_line_uses_only_tun_listen_errors_and_specific_causes() {
        use TunFaultKind::*;
        for (kind, reasons) in [
            (
                PermissionDenied,
                &[
                    "Access is denied",
                    "permission denied",
                    "Operation not permitted",
                    "Administrator",
                    "elevated",
                    "privilege",
                    "CAP_NET_ADMIN",
                    "EPERM",
                    "EACCES",
                ][..],
            ),
            (
                AdapterOrPortConflict,
                &[
                    "already exists",
                    "file exists",
                    "address already in use",
                    "only one usage of each socket address",
                    "resource busy",
                    "conflict",
                    "object already exists",
                ],
            ),
            (
                DriverOrDeviceUnavailable,
                &[
                    "Wintun",
                    "driver",
                    "load library",
                    "dll",
                    "signature",
                    "image hash",
                    "/dev/net/tun",
                    "no such device",
                    "no such file",
                    "CreateAdapter",
                ],
            ),
            (ListenFailed, &["", "unknown error secret=xyz"]),
        ] {
            for reason in reasons {
                assert_eq!(
                    classify_core_line(&format!("level=ERROR START Tun Listening Error: {reason}")),
                    Some(kind)
                );
            }
        }
        assert_eq!(
            classify_core_line("start tun listening error: WintunCreateAdapter: access is denied"),
            Some(PermissionDenied)
        );
        assert_eq!(
            classify_core_line(
                "start tun listening error: WintunCreateAdapter: object already exists"
            ),
            Some(AdapterOrPortConflict)
        );
        assert_eq!(
            classify_core_line("unrelated driver permission denied"),
            None
        );
    }

    #[test]
    fn all_tun_fault_codes_and_wire_values_round_trip() {
        use TunFaultKind::*;
        for (kind, wire) in [
            (ElevationRequired, "elevation_required"),
            (PermissionDenied, "permission_denied"),
            (DriverOrDeviceUnavailable, "driver_or_device_unavailable"),
            (AdapterOrPortConflict, "adapter_or_port_conflict"),
            (StartupTimeout, "startup_timeout"),
            (CoreExited, "core_exited"),
            (ListenFailed, "listen_failed"),
        ] {
            let value = serde_json::to_value(kind).unwrap();
            assert_eq!(value, wire);
            assert_eq!(serde_json::from_value::<TunFaultKind>(value).unwrap(), kind);
            let fault = kind.fault();
            assert_eq!(fault.code, format!("TUN_{}", wire.to_ascii_uppercase()));
            assert_eq!(TunFaultKind::from_fault_code(&fault.code), Some(kind));
            assert_eq!(fault.message, kind.message());
        }
        assert_eq!(TunFaultKind::from_fault_code("LOCAL_ERROR"), None);
    }
}
