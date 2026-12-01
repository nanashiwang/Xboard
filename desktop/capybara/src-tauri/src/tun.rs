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
        "本机 TUN 未开启。请从托盘退出后，以管理员身份运行卡皮巴拉，并检查其他 VPN 是否占用网卡。"
    } else {
        "本机 TUN 未开启。请确认 /dev/net/tun 可用，并由管理员为已安装的 mihomo 内核授予 CAP_NET_ADMIN 权限。"
    }
}
