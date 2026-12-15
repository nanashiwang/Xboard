# Agent Note: 等待 Windows 本机 TUN 就绪并交接管理员实例

Status: implemented

## Problem

0.1.28 的 Windows 日志里，Mixed 端口开始监听后又过了 2.69 秒，Wintun 网卡才开始监听。旧 `ExpectedConfig` 检查端口、分流模式、代理组和规则，这些条件可以在建卡期间全部满足。`wait_ready` 因此提前返回。紧接着 `worker_main` 只做一次 `verify_tun(true)`，内核的无锁 `GET /configs` 此时仍可能返回 `tun.enable: false`。工作进程据此中止内核并提示用户检查权限，即使其已经以管理员身份运行。旧 `check-tun.py` 自行启动 Mihomo，轮询 `tun.enable` 最多 30 秒，绕过了 `worker_main` 的这次提前判断。[0.1.28 构建日志，Run 46597607531](https://github.com/nanashiwang/Xboard/actions/runs/46597607531)

## Decision

`ExpectedConfig.require_tun` 取自本机生成的启动配置。连接 TUN 时，`wait_ready` 除原有条件外还等待 `tun.enable` 为真，再执行最终确认。Windows 本机 TUN 的就绪等待上限为 60 秒。Mihomo v1.19.33 的 [server_windows.go](https://github.com/MetaCubeX/mihomo/blob/v1.19.33/listener/sing_tun/server_windows.go#L13-L24) 最多尝试建卡三次，每次仅[等待 Wintun 设备接口](https://github.com/WireGuard/wintun/blob/0.14.1/api/adapter.c#L489)就可能耗时 15 秒。60 秒覆盖 3×15 秒的重试窗口，并为其他初始化步骤留出余量。

[就绪探针](../../../../desktop/capybara/src-tauri/src/engine.rs)依次检查 `/configs`、`/proxies`、`/rules` 和 Mixed 端口。整轮共用 2 秒，前一阶段尚未就绪就跳过后续请求。外层每 200 毫秒检查取消、内核退出和监听失败，即使 HTTP 响应阻塞也能提前结束等待。

生产 TUN 的 `log-level` 保持 `"error"`，系统代理使用 `silent`。[工作进程](../../../../desktop/capybara/src-tauri/src/engine/worker.rs)持续排空 stdout 和 stderr，仅在启动阶段取每行前 2048 字节在内存中分类，第一条匹配的监听错误即可结束等待。原始行随即丢弃。`TunFaultKind` 区分需提权、权限受限、驱动或设备不可用、网卡或端口占用、超时、内核退出和其他监听错误。复制的[诊断摘要](../../../../desktop/capybara/src/model.ts)只接受白名单内的接管方式、提权状态和故障类别。

[`startup_diagnostics.rs`](../../../../desktop/capybara/src-tauri/src/engine/startup_diagnostics.rs) 仅在 `#[cfg(test)]` 下编译。只有 Windows TUN 测试把内核日志级别调到 `warning` 以捕获重试。失败时报告探测轮次、耗时、固定阶段和错误标签、HTTP 状态码，以及每路最多 8 条白名单事件。诊断不输出原始日志、响应正文、路径或节点信息。

Windows 用 `TokenElevation` 读取当前令牌，在拆除现有连接之前拦住明确未提权的 TUN 请求。断开时，首页提供「以管理员身份重启」。用户点击后，旧实例停止连接并恢复代理，通过系统 UAC 启动同一可执行文件，仅传 `--capybara-wait-exit <pid>`。新实例在注册单实例插件前最多等待旧进程 15 秒。取消授权时旧实例继续可用，用户可以改选系统代理。运行中的更新会阻止重启。[Windows 授权与等待](../../../../desktop/capybara/src-tauri/src/tun.rs)

Windows 和 Linux 的 `native_tun_transports` 用 `Engine::start_selected` 启动打包内核，以管道进入和 `worker_main` 共用的 `worker_io`。Python 的 `--serve-node` 只提供回环测试节点。macOS 保留原有临时 utun 授权夹具。

## Alternatives considered

- **常驻 Windows Service** 可以让普通用户界面重复使用高权限服务，但安装、升级和卸载都要维护服务，还需要为不同用户设计 IPC 权限。此次用户主动开启 TUN 时，通过现有客户端请求 UAC 即可。
- **固定延迟后再检查** 可以跨过这次 2.69 秒的建卡窗口，却让已经就绪的连接和已知失败都多等。按监听状态放行，才能同时兼顾慢启动和明确报错。
- **保留原始日志** 有助于定位罕见错误，但日志可能包含本地路径、节点和地址。固定类别能给出下一步操作，也能控制复制到反馈单的信息。未识别的监听错误归入通用类别。

## Verification

`cargo test --locked` 覆盖三个慢响应在一轮内完成、复用连接停滞后恢复、取消与监听错误提前返回，以及日志事件数量和字段限制。Windows 和 Linux 另由 CI 在有权限的环境运行 `native_tun_transports`，验证 TCP 和 UDP 收发。

## Consequences

Windows 慢启动按实际网卡状态放行。若内核一直没有就绪，也没有可识别的错误，就绪检查会等到 60 秒期限届满。跨页切换普通节点或家宽时，界面按操作序号接收结果，失败时重新读取当前快照。维护者需要随内核日志格式变化复核故障分类。在 UAC 中输入其他管理员账号会切换到该用户隔离的数据目录和凭据库，可能需要重新登录。真实 Windows UAC 的同意、取消与异账号重启仍待实机验收。

本篇延伸已有的接管决定与分流配置就绪检查，桌面架构、各平台接管范围及家宽系统代理策略仍沿用原决定。[本机 TUN 接管决定](../feature/2026-12-01-capybara-local-tun.md) · [分流配置就绪检查](../feature/2026-10-26-capybara-routing.md) · [排查与验收记录](../../../../progress-log.md#win-tun-fix-20261215)
