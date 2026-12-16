<a id="win-tun-fix-20261215"></a>

## 2026-12-15 卡皮巴拉 0.1.29 修复 Windows 本机 TUN 启动竞态与一键提权

用户在 Windows 打开 TUN 时收到这条提示。

> 不能打开tun模式。本机 TUN 未开启。请从托盘退出后，以管理员身份运行卡皮巴拉，并检查其他 VPN 是否占用网卡。

0.1.28 发布构建中，从 Mixed 端口监听到 TUN 监听，Windows x64 用了 2.69 秒，Linux x64 约 2 毫秒，Apple Silicon 约 6 毫秒，Intel Mac 约 17 毫秒。旧 `ExpectedConfig` 缺少 `tun.enable` 条件，后续无锁 `GET /configs` 在建卡期间可能读到 `false`，导致客户端误报并停掉内核。关窗只会隐藏到托盘，再用管理员身份启动可能唤回原有普通实例。生产配置用 `silent` 且丢弃两路内核输出，单凭用户看到的提示无法区分权限、驱动或占用。旧 Python 验收直接启动内核并自行等待 TUN，跳过了生产 `worker_main` 的判断。[Run 46597607531](https://github.com/nanashiwang/Xboard/actions/runs/46597607531)

0.1.29 将网卡状态纳入就绪条件，增加脱敏故障类别与首页管理员重启入口。普通节点和家宽跨页切换后，较早操作返回的状态或错误不会覆盖新连接。[方案与取舍](./.agents/notes/implemented/bug-fix/2026-12-15-capybara-windows-tun-startup.md)

- **版本升级后本地复测（macOS）**　`npm test` 退出 0（Vitest 13 个文件、107 项通过，Node 脚本 17 项通过）。`npm run build` 退出 0。`cargo fmt --check`、`cargo test --locked` 均退出 0，Rust 89 项通过、3 项按环境忽略（原生钥匙串、特权 TUN 收发、在线家宽端点）。`python3 .agents/workflow.py verify` 退出 0，笔记目录、格式、相对链接与归档封印检查通过。
- **交付前的独立验收**　Playwright 在 1440×900、1180×780、1180×720、1000×620、760×620、390×844 六个视口验证提权条、模拟重启和切回系统代理，退出 0。Carbon 审查 Rust 后端通过，Astra 的前端终审及 4 项追加竞态复验通过，Neon 已复核桌面和移动实图。真实 Windows UAC 的同意、取消和异账号重启仍待实机验收。

**首轮四平台 CI**　[`master` 提交 f61da00](https://github.com/nanashiwang/Xboard/commit/f61da002c3eb8972ea96015eed74adc280a67838) 的 [Capybara Desktop Run 49533796185](https://github.com/nanashiwang/Xboard/actions/runs/49533796185) 未通过。macOS arm64 与 Linux x64 构建通过，Linux 的 `native_tun_transports` 用时 0.27 秒。Windows x64 同一测试在 36.10 秒报 `TUN_STARTUP_TIMEOUT`。Intel Mac 的钥匙串授权和 PX-1、PX-2 交错连接测试失败，另 105 项通过。

- **Windows**　原有 35 秒期限短于 Wintun 三次设备等待可能占用的 45 秒。首轮日志无法确认具体卡在哪一步。Windows TUN 现在最多等待 60 秒，分阶段探测每轮共用 2 秒，仍每 200 毫秒检查取消、内核退出和监听失败。测试失败时输出脱敏阶段和事件，生产 TUN 保持 `error` 级别。
- **Intel Mac**　家宽连接测试在切换场景前恢复模拟后端快照，防止轮询读到上一个场景故意植入的迟到状态。钥匙串测试将异步断言等待上限调至 5 秒，结束后恢复为 1 秒。两处改动只涉及测试。
- **跨厂商复审**　Carbon 审查 Rust 后端为 PASS，Astra 审查 Carbon 的前端测试修复为 PASS。
- **修复后本地复测（macOS arm64）**　`npm test` 退出 0，Vitest 13 个文件共 107 项通过，Node 脚本 17 项通过。`npm run build` 退出 0。`cargo fmt --check`、`cargo check --locked --bins`、`cargo test --locked` 均退出 0，Rust 92 项通过、0 项失败、3 项按环境忽略（原生钥匙串、特权 TUN 收发、在线家宽端点）。`python3 .agents/workflow.py verify` 退出 0，本地 75 篇笔记的目录、相对链接和格式通过检查，归档与封印均为 0。

**第二轮四平台 CI（已全绿）**　[`master` 提交 3ca2a22e](https://github.com/nanashiwang/Xboard/commit/3ca2a22e8f9a87c24b2c6bf5d887587aa2a9980f) 触发的 [Agent Workflow Notes Run 49571396579](https://github.com/nanashiwang/Xboard/actions/runs/49571396579)、[Docker Build and Publish Run 49571396276](https://github.com/nanashiwang/Xboard/actions/runs/49571396276) 与 [Capybara Desktop Run 49571396309](https://github.com/nanashiwang/Xboard/actions/runs/49571396309) 全部通过（`push` 事件下 `Prepare Developer ID`、`Sign service entrypoints` 与 `publish` 按工作流设计保持跳过，正式签名/公证与发布在 `workflow_dispatch publish=true` 时执行）：

- **Windows x64**（[Job 152637610125](https://github.com/nanashiwang/Xboard/actions/runs/49571396309/job/152637610125)）：✅ 通过。Rust 常规测试 97 通过、0 失败、2 忽略（19.40 秒），生产路径原生 Windows TUN 收发测试 `native_tun_transports` 通过且耗时 **2.54 秒**，已上传 `capybara-x86_64-pc-windows-msvc` 安装包产物（28.8 MB）。
- **macOS arm64**（[Job 152737480459](https://github.com/nanashiwang/Xboard/actions/runs/49571396309/job/152737480459)）：✅ 通过（前两次因 GitHub `macos-15` 托管队列超 15 分钟未分配 runner 自动取消，第 3 次 `rerun --failed` 在队列恢复后 3 分 55 秒完成）。前端测试、Rust 常规测试、原生 TUN 收发（约 2 秒）与安装包构建全部通过，已上传 `capybara-aarch64-apple-darwin` 产物（83.9 MB）。
- **Intel Mac**（[Job 152637610105](https://github.com/nanashiwang/Xboard/actions/runs/49571396309/job/152637610105)）：✅ 通过。前端 Vitest（107/107）与 Node 测试、Rust 测试、原生 TUN 收发与安装包构建全部通过，已上传 `capybara-x86_64-apple-darwin` 产物（88.3 MB）。
- **Linux x64**（[Job 152637610675](https://github.com/nanashiwang/Xboard/actions/runs/49571396309/job/152637610675)）：✅ 通过。前端测试、Rust 测试、原生 TUN 收发与打包全部通过，已上传 `capybara-x86_64-unknown-linux-gnu` 产物（159.1 MB）。

**GitHub Release 0.1.29 正式签名发布**　[四目标签名发布 Run 49603301159](https://github.com/nanashiwang/Xboard/actions/runs/49603301159)（`workflow_dispatch publish=true`，基线 `master @ 19c2b0b9`）于北京时间 2026-12-16 01:51 完成（首轮 macOS arm64 因 `macos-15` 队列超 15 分钟自动取消，`rerun --failed` 补跑后 3 分 55 秒通过并自动完成 `publish`）。四目标（[macOS arm64](https://github.com/nanashiwang/Xboard/actions/runs/49603301159/job/152764468501)、[Intel Mac](https://github.com/nanashiwang/Xboard/actions/runs/49603301159/job/152764472468)、[Windows x64](https://github.com/nanashiwang/Xboard/actions/runs/49603301159/job/152764470956)、[Linux x64](https://github.com/nanashiwang/Xboard/actions/runs/49603301159/job/152764571393)）均通过原生 TUN 收发、macOS Developer ID / Keychain 交接、Tauri 更新签名与入口签名校验。[正式版 0.1.29](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.29) 已设为 `latest`，已回读核对全部 21 项附件、`SHA256SUMS.txt` 全部 16 项摘要、`capybara-latest.json` / `capybara-current.json` / `capybara-hub.json`（均含 `0.1.29` 四平台条目）及签名入口清单 `capybara-entrypoints.json`。

**官网主站 0.1.29 上线与公网验收（已通过）**　下载清单提交 [4476e887](https://github.com/nanashiwang/Xboard/commit/4476e8872246cd7b255d135f26c756c216e26f0d) 将 `.docker/downloads/manifest.json` 增补 0.1.29 全部 15 项权威资产与指针（219 → 230 项，保留历史版本），本地下载目录测试 16 项／169 断言、下载同步 7 项、Hub 域名 5 项、Hub 恢复与邀请脚本 8 项及静态包构建校验全部通过，并经 Carbon 独立审查 PASS。推送后的 [主站文件同步 Run 49701807658](https://github.com/nanashiwang/Xboard/actions/runs/49701807658)、[镜像构建 Run 49701804750](https://github.com/nanashiwang/Xboard/actions/runs/49701804750)、[Website Home Checks Run 49701804723](https://github.com/nanashiwang/Xboard/actions/runs/49701804723) 与 [官网生产部署 Run 49702810740](https://github.com/nanashiwang/Xboard/actions/runs/49702810740) 全部通过；生产容器 `xboard-xboard-1` 状态为 `Healthy`，运行版本 `4476e887`。公网回读确认：`https://capybarago.uk/clients` 已列出全部 5 个 0.1.29 安装包；`capybarago.uk/downloads/capybara-current.json`、`capybarago.uk/downloads/capybara-entrypoints.json`、`taige.us/downloads/capybara-latest.json`、`app.capybarahub.fyi/downloads/capybara-current.json` 的 SHA-256 均与 Release 一致；主站 5 个 0.1.29 安装包的 `Range: bytes=0-0` 均返回 `206` 与精确总字节数。

**后续架构方向与未执行项**　客户端正常升级直接走自有服务器 `capybarago.uk/downloads/capybara-current.json`（更新器双源比对取较新版本，主站可达即升至 0.1.29）。用户反馈不再希望版本发布依赖 Cloudflare Pages，确定后续调整架构将 `capybarahub.fyi` 迁离 CF Pages（改为自有服务器 Nginx 静态导航 + 复用既有 `/srv/xboard-downloads` 与 `sync-downloads` 自动同步；取舍为放弃 CF Worker 代理 GitHub 的独立于主服务器容灾，保留多域名入口与全自动发布流程）。因此本次 0.1.29 不向 Cloudflare Pages 推送部署，也不执行依赖 CF Pages 的 `Verify Capybara Distribution`；真实 Windows 桌面 UAC 交互仍待实机复验。[桌面构建工作流](./.github/workflows/capybara-desktop.yml) · [正式版 0.1.29](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.29)

<a id="local-tun-20261201"></a>

## 2026-12-01 桌面 0.1.28 本机 TUN 与首页接管方式

用户希望这台电脑的游戏和命令行走所选线路。首页将「系统代理 / 本机 TUN」放在当前节点下方，另保留分流模式。登录仅准备节点，点连接时才接管。Mac 的内核和订阅保持普通用户权限，系统授权负责本次虚拟网卡、路由和临时 DNS。[决策与取舍](./.agents/notes/implemented/feature/2026-12-01-capybara-local-tun.md)

本地前端 95 项、发布脚本 17 项，Rust 79 项通过，另有 3 项按环境运行。生产前端构建通过。Playwright 核对 760×620、1000×620、1180×780 控件可见性，测试了选择 TUN。独立 Linux 网络命名空间内，未设代理的 TCP 和 UDP 均通过所选测试节点返回特定字节，断开后网卡已消失。本机现有 macOS 网络未切换，真实账号游戏与系统授权弹窗未现场验收。隔离环境额外验证了缺权限时网卡保持关闭，全量默认路由开启后普通 TCP/UDP 仍命中所选节点，断开后内核策略路由与连接前逐条相同。

[四目标签名发布](https://github.com/nanashiwang/Xboard/actions/runs/46597607531)于北京时间 15:28 完成。Apple Silicon、Intel Mac、Windows x64、Linux x64 的普通 TCP、UDP 测试均通过；Mac 使用 runner 管理权限替代交互授权。[正式版 0.1.28](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.28) 标签指向 master 的 92bf361。已核对 21 项附件、更新索引和校验清单。下载目录测试 16 项／169 个断言、同步测试 7 项、Hub 测试 8 项通过，静态包校验通过。

下载清单 f69a6f4 的[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/46599299970)、[主站文件同步](https://github.com/nanashiwang/Xboard/actions/runs/46599347989)和[官网部署](https://github.com/nanashiwang/Xboard/actions/runs/46600122521)通过。生产容器 Healthy，运行版本为 f69a6f4。备用下载站 Pages 生产部署 fe3bf429-44d4-4794-9e31-4a4bfb72f935。[独立分发验收](https://github.com/nanashiwang/Xboard/actions/runs/46599902356)通过，覆盖 21 个发布附件、两路更新签名与备用域整包。公网回读两站更新索引与 Release 摘要一致，两个下载页均列出五个新版安装包，主站五个文件的 Range 均返回 206 和正确总长度。

<a id="desktop-release-20261201"></a>

## 2026-12-01 卡皮巴拉 0.1.27 正式发布

用户确认复用 YuanHeng 的 Apple 发行身份。本地核对证书、私钥与导出密码匹配后，通过 GitHub Secrets 为 Xboard 配置签名。在 Apple Silicon 和 Intel runner 上，两个分别签名的探针成功交接钥匙串条目，安装包通过应用标识和签名校验。Intel 首轮前端测试等待「恢复登录」按钮超时，本地复跑该文件 7 项通过；在原提交仅重跑失败任务后，四目标构建及发布通过。签名和发布过程未操作生产用户的登录凭据。

[正式发布工作流](https://github.com/nanashiwang/Xboard/actions/runs/46571468644)于北京时间 12:02 发布 [0.1.27](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.27)，标签指向 master 的 ee56364。Release 含 21 项附件。回读核对文件名、大小和 SHA-256，并比对公开更新索引与合并校验清单。官网清单保留旧包；本地下载目录 16 项／169 个断言、同步脚本 7 项、Hub 8 项检查及静态站构建通过。[Mac 登录决定](./.agents/notes/implemented/bug-fix/2026-11-23-capybara-upgrade-session.md)

下载清单 acae1b0 已推送 master，README 和本日志已从 GitHub 按该提交逐字节核对。[主站文件同步](https://github.com/nanashiwang/Xboard/actions/runs/46573351610)、[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/46573324292)和[官网部署](https://github.com/nanashiwang/Xboard/actions/runs/46573860529)均通过。生产容器 Healthy，运行版本为 acae1b0。Hub 生产部署编号为 d64cf874-4131-41b5-bada-5c306ea4c458。

[独立分发验收](https://github.com/nanashiwang/Xboard/actions/runs/46573597630)核对了 21 项 Release 附件、Hub 的 7 个完整包和 2 份恢复数据，并验证两路四平台更新签名及入口签名。公网另行核对主站五个安装包的 206 响应及总大小，两站更新索引摘要与 Release 一致，两个下载页均列出新版安装包。用户正在使用的客户端未做覆盖升级或登录迁移实测。

<a id="desktop-review-20261201"></a>

## 2026-12-01 桌面 0.1.27 发布前审查

复核 4470e23 的连接与节点选择路径。普通节点复用同一内核控制器，切换节点时仍在途的旧检测可能覆盖新节点状态。手动复检在完成时才更新检测序号，断开重连后也可能写回旧结果。现在线路选择或配置重载会作废旧线路的检测，手动与自动检测在发起时各自领取序号。套餐缓存也核对服务端到期时间，到期或时间格式异常时重新查询。[连接检测决定](./.agents/notes/implemented/feature/2026-12-01-capybara-instant-connect.md)

本地 Rust 78 项通过，2 项按原设置忽略（钥匙串人工操作、在线家宽端点）。回归覆盖同控制器切换线路、重连、手动与自动检测交错以及套餐恰在缓存期内到期。前端 94 项、发布脚本 17 项、生产前端构建、Rust 格式和 Clippy 检查通过。隔离 SQLite 环境中的商店与 Stripe Checkout 回归 31 项、222 个断言通过。扩大至 Desktop 与 Payments 后，116 项中 115 项通过、1 项因环境缺少 sing-box 二进制跳过，共 1145 个断言。

[修复提交 4b63f9b](https://github.com/nanashiwang/Xboard/commit/4b63f9bec425441e5b8e2d3af67969ae9966c76d) 已推送 master，并从 GitHub 按该提交逐字节核对 README 和本日志。[四目标桌面构建](https://github.com/nanashiwang/Xboard/actions/runs/46567696455)完成，四份 Actions 安装包构建产物均已上传。Windows 首轮家宽集成测试等待本地内核就绪 35 秒超时，同一提交仅重跑失败任务后通过，首次超时的具体原因尚未确认。[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/46567696433)和[容器镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/46567696395)均通过。

审查当时，0.1.27 等待发行签名，仓库缺少 `APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD`，本机钥匙串也没有有效发行身份。当时公开版本为 [0.1.25](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.25)。本次未部署，也未实测生产客户端升级。

<a id="capybara-instant-connect-20261201"></a>

## 2026-12-01 卡皮巴拉连接即时反馈

[同节点对照](#same-node-sr-compare-20261201)确认慢在连接流程：点击连接或未连接时点节点会依次同步账号（实测每次约 2–3 秒，偶尔超 5 秒）、选择节点、开启系统代理、经节点访问 204（最长 12 秒），完成后才显示已连接。已连接切换节点不再同步和检测，本身很快。

原生将 `activate_connection` 的检测参数去掉，系统代理开启后立即返回，设置 `connection_checking`。`connect_to` 返回控制器与 generation，命令释放 Runtime 锁后启动后台检测。检测完成前再次断开、连接、关停或手动检测都会递增 generation，过期结果被丢弃；控制器已变化或连接已断开时同样丢弃。结果由 2 秒 `snapshot` 轮询带回界面。检测失败沿用「连接待检查」和原有错误文字。最近一次账号同步在 60 秒内、成功、套餐为 active、内核已就绪时，连接前跳过 `self.sync()`。任一条件不满足时，仍按原流程先同步。

前端 `connection_checking` 默认 false。已连接且 checking 时，状态显示「已连接 · 检测中」，节点副标题「正在检测线路…」。检测按钮转圈且不可点击。检测失败沿用「连接待检查」，成功显示「已连接」。Dev 预览模仿了 2.5 秒检测窗口。

原生更新了现有 4 项测试并补 2 项：过期 generation 或控制器已变化时结果被丢弃；`subscription_fresh` 的边界（60 秒、时钟回拨、同步错误、非 active、内核未就绪）。前端补 2 项：检测中→已连接、检测中→连接待检查。浏览器预览验证了明暗主题下「检测中」和按钮转圈。尚未在打包后应用实测点击到显示已连接的耗时。原生 77 项通过，前端 94 项通过，生产构建与 clippy、发布脚本检查通过。

更新决策笔记 `.agents/notes/implemented/feature/2026-12-01-capybara-instant-connect.md`，接管[点击节点即连接](./.agents/notes/implemented/feature/2026-10-27-capybara-select-connect.md)的部分决定（连接前账号同步和检测完成才显示已连接），并在[节点准备](./.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)加入互链说明。同步 `docs/FEATURE_MAP.md`、`README.md`、`desktop/capybara/README.md` 和 `desktop/capybara/RELEASE_NOTES.md`。此功能已随 4470e23 推送，四目标构建通过。后续修复及发布状态见[发布前审查](#desktop-review-20261201)。

<a id="same-node-sr-compare-20261201"></a>

## 2026-12-01 卡皮巴拉与 Shadowrocket 同节点对照

用户反馈卡皮巴拉延迟和按钮反馈明显不如 Shadowrocket，并确认 Shadowrocket 导入的是同一卡皮巴拉订阅。00:35–00:55 在本机对照，目标为 HTTPS 204，单次限时 10 秒，三条路径逐轮交替请求。

- Shadowrocket 关闭时，卡皮巴拉 0.1.25 选中美国02，与隔离内核（同版 mihomo、相同美国01节点参数、绑定 Wi-Fi、入口固定为 143.203.200.5）交替各测 6 次，均为 6/6 成功，耗时 1.0–4.1 秒与 1.0–2.4 秒。卡皮巴拉此前一组 2.5–5 秒的数据来自家宽代理模式，已排除在普通节点对照之外。
- Shadowrocket 开启隧道后，经出口 IP 核对它使用美国02（192.220.24.147）。第一轮隔离内核误用美国01，第二轮改为美国02，三方节点一致：

| 路径（同为美国02） | 成功 | 中位 | 范围 |
|---|---|---|---|
| Shadowrocket 本地代理 | 9/10 | 2.99 s | 2.32–4.66 s |
| 隔离内核，绑定 Wi-Fi | 9/10 | 1.80 s | 1.01–4.27 s |
| 卡皮巴拉，被 Shadowrocket 隧道接管 | 10/10 | 4.00 s | 2.55–6.20 s |

- 第一轮（隔离内核为美国01）趋势相同：Shadowrocket 中位 2.63 s，卡皮巴拉经隧道 4.17 s；隔离内核 7/10，三次在 5.0 秒报连接失败，Shadowrocket 的一次失败等满 10 秒。

结论：同节点下卡皮巴拉内核与节点参数不慢于 Shadowrocket。两者同时运行时，卡皮巴拉连入口的流量被 Shadowrocket 隧道再转一次，中位延迟约增加三分之一以上；入口跨境丢包仍是两款客户端的共同瓶颈，见[入口丢包诊断](#stage1-mobile-loss-20261130)。按钮反馈慢另有原因：连接流程会先完成账号检查、系统代理设置和经节点的外网检测，然后才更新界面。

后续可选：卡皮巴拉出站绑定物理网卡或检测到其他 VPN 时提示；连接按钮先更新界面，检测放到后台；改进入口线路。各方案均未实施。测试用的隔离配置含节点凭据，仅存放在本机私有临时目录，测完已删除。本次只读诊断，未改客户端或服务器，无部署和新 Release。

<a id="desktop-probe-window-20261130"></a>

## 2026-11-30 首页节点测速时限与结果

11 月 24 日 Mac 用同一内核和 HTTPS 目标交替测五条普通线路，各三轮。5 秒下 7/15 返回延迟，8/15 超时；12 秒下 12/15 返回延迟，3/15 超时。两组请求独立，无法逐一配对。生产监控同期通过五条线路的出口和 UDP 检查。[现场记录](#desktop-node-timeouts-20261124)

本轮实机内核正在服务家宽配置，未切换连接。另起同版 Mihomo v1.19.33 和受控回环 HTTP 目标，用相同响应条件比较两种期限。

| 目标行为 | 5 秒 | 12 秒 |
| --- | --- | --- |
| 6 秒后返回 204 | 内核 504 | 返回 6008 ms |
| 14 秒后返回 204 | 内核 504 | 内核 504 |
| 端口拒绝连接 | 立即 503 | 立即 503 |
| 立即返回 200 | 返回 3 ms | 返回 3 ms |

0.1.27 将 5 秒保留为慢响应阈值。成功时还回读固定目标的 204 校验记录，避免把表中的 200 误报为通过。504、本次不可达、本地错误各自显示；TCP 入口照常单测。对照只验证显示与时限，不代表生产线路质量变化。[测速决定](./.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

本地前端 92 项、发布脚本 17 项通过，前端生产构建通过。Rust 76 项通过，2 项按原设置忽略。真实内核回归覆盖慢速成功、拒连、超时、错误目标状态和控制器错误。760×620 浏览器预览中，明暗主题的慢响应和超时文字均可见，节点行无横向溢出。本机另行构建 arm64 App 与 DMG，核对版本 0.1.27，镜像通过 hdiutil 校验。

12 月 1 日，[功能提交 5ffa2b8](https://github.com/nanashiwang/Xboard/commit/5ffa2b89f2f02ba21458005c65c9f33a533f14c4) 已推送 master，README 和本日志已按该提交回读。[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/46456782700)及[四目标桌面构建](https://github.com/nanashiwang/Xboard/actions/runs/46456782718)通过，四份 Actions 构建产物均已上传。Apple Silicon 首轮因 GitHub runner 容量不足取消，在同一提交单独重跑后通过。正式发布仍缺仓库 Actions Secrets `APPLE_CERTIFICATE` 和 `APPLE_CERTIFICATE_PASSWORD`。0.1.27 尚无 Release，未更新官网、未在生产客户端升级验收。当前公开版本仍为 [0.1.25](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.25)。

<a id="stage1-mobile-loss-20261130"></a>

## 2026-11-30 Mac 已登录但五条节点同时超时：入口跨境丢包

用户反馈本机卡皮巴拉已登录但节点不可用。23:10 起排查，本机 0.1.25 内核 v1.19.33 正常运行，订阅含五条普通线路，均使用 `node.lumavia.fyi`（第一阶段 143.203.200.5）。Shadowrocket 同时运行，系统代理与默认路由属于它的隧道。上轮同类现象见[首页测速超时对照](#desktop-node-timeouts-20261124)。

- 经实际内核控制接口逐条测 HTTPS 204，共四轮：一轮五条全部超时，一轮四条成功（614 ms–3.4 s），另两轮几乎全部失败。失败时五条同时发生，自动选择组仍指向已失败的线路，内核日志为入口连接被取消和经代理的 DoH 超时。指定 Capybara 本地代理访问检测地址也超时。
- 固定入口 IP、保留域名校验各请求 8 次：绑定 Wi-Fi 7/8 成功，耗时 1.4–7.2 秒；经 Shadowrocket 隧道 5/8 成功，耗时 4.2–7.1 秒。同一时段绑定 Wi-Fi ping 国内公共 DNS 无丢包，ping 入口两次分别丢包 30% 与 22.5%，RTT 约 200 ms。本机宽带出口属于中国移动，入口反向 ping 无回应，丢包发生在去程还是回程仍未确定。
- 23:33 只读登录入口：Nginx、WireGuard、防火墙、fail2ban、入口采集器均为 active，已运行 26 天，负载 0.05，CPU 空闲约 91%，可用内存约 1.2 GB，网卡无错误，健康页返回 `vpn-stage1-ready`，实时流量约 15 Mbps、434 个已建立连接。当时 10 秒 TCP 重传率为 6.3%，开机累计约 3.4%。入口到 119.29.29.29 无丢包。本机到入口的一次 SSH 会话中途超时断开。
- 美国看板服务器对照：ping 入口 3×20 次 0% 丢包，RTT 69 ms；健康页 6/6 返回 200，耗时 0.27–0.35 秒。

结论：入口主机和服务正常，五条线路共用的中国移动到洛杉矶跨境路径在晚高峰丢包，Shadowrocket 隧道叠加后更慢。短期建议测试 Capybara 时退出 Shadowrocket 或关闭其隧道；长期可选移动线路更好的入口，或推进[双入口提案](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md)。退出 Shadowrocket 后的复测、其他运营商对照和入口两端抓包均未执行。

本次只读诊断，未改服务器、客户端或代码；无部署和新 Release，客户端沿用 0.1.25。

<a id="desktop-node-timeouts-20261124"></a>

## 2026-11-24 Mac 首页五条节点测速超时

用户反馈卡皮巴拉首页测速频繁超时，Shadowrocket 日常使用正常。22:56 开始排查时，卡皮巴拉 0.1.25 的内核和 Shadowrocket 隧道同时运行，macOS 有效 HTTP 代理属于 Shadowrocket，入口公网 IP 的默认路由经 utun。系统解析入口域名得到保留地址；卡皮巴拉的入口 TCP 探针会将它标为“无真实地址”。Shadowrocket 当前测速设置为 TCP。[首页探针实现](./desktop/capybara/src-tauri/src/nodes.rs) · [HTTPS 测速与连接检测](./desktop/capybara/src-tauri/src/engine.rs)

- 随后在后台打开卡皮巴拉，保留 Shadowrocket 连接。用实际运行内核的首页测速接口，对五条订阅逐轮并发请求原 HTTPS 204 目标。交替测三轮，5 秒限时有 7/15 次返回延迟、8 次返回 504；另三轮 12 秒限时有 12/15 次返回延迟，3 次返回 504。各轮使用新的请求。随后保留 5 秒限时，在两轮五路并发和两轮逐条检测之间切换，同时测通过 3/10，逐条测通过 5/10；单条测也复现超时。
- 同一目标、同一轮次分别指定两款客户端的本地代理，限时 12 秒。卡皮巴拉 5/6 次取得 204，耗时 2.57–11.21 秒，另一次 TLS 出错；Shadowrocket 5/6 次取得 204，耗时 2.99–5.04 秒，另一次超时。这组比较未锁定两款客户端使用同一出口。
- 五条订阅共用一个 TLS 入口。固定入口 IP、保留域名校验、绑定物理 Wi-Fi 仅请求入口健康页，首组 8 次中 7 次成功，1 次在 TCP 和 TLS 已完成后等到 12 秒超时。与两款代理同期再测 6 次，5 次成功，1 次在 TLS 完成后等到 8 秒超时。
- 以隔离的同版内核和相同节点参数固定入口 IP，每轮测五条。5 秒组经默认路由通过 0/25，绑定 Wi-Fi 通过 6/25；稍后 12 秒组两条路径各通过 14/15。这组固定 IP 的对照使用不同于正式应用的解析环境，轮次也处在不同时间，只用于定位路径和时限对结果的影响。
- 23:05，生产面板经现有监控身份访问 HTTPS 并核对实际出口 IP，再完成 UDP DNS 查询。五条普通线路及另一条自建线路本轮均通过。后续若要定位丢包方向，需在同一失败窗口匹配客户端请求和入口两端的记录。[生产检查](https://github.com/nanashiwang/Xboard/actions/runs/45421376814) · [上轮入口逐段对照](#friendhosting-stage-check-20261122) · [测速设计](./.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

本次只记录诊断数据，客户端沿用 0.1.25，无部署和新 Release。

<a id="desktop-session-wallet-026"></a>

## 2026-11-23 桌面跨版本登录与钱包充值

用户反馈升级后反复登录，并要求在可用余额旁直接充值。查明旧 Mac 版使用临时签名和二进制摘要钥匙串条目。0.1.26 正式包改用 Developer ID 与稳定设备条目，首次读取旧版有效会话由用户主动恢复。测试隔离了真实凭据，本机按用户选择保留已登录的 0.1.23。[登录迁移决定](./.agents/notes/implemented/bug-fix/2026-11-23-capybara-upgrade-session.md)

桌面新增充值表单及历史。支付回调确认后入账本金，支持手续费、重复通知与取消后晚到款。设备下单、收银台和网关回调采用测试支付记录，生产未操作真实资金。[充值决定](./.agents/notes/implemented/feature/2026-11-23-wallet-topup.md)

本地桌面前端 92 项、发布脚本 17 项、原生 75 项通过（另 2 项忽略），前端构建通过。服务端桌面与支付测试 116 项、1145 个断言、1 项跳过。正式版两种 Mac 签名与跨程序凭据验收需在配置 Developer ID 的 GitHub 发布环境运行。功能提交 `ccb9058` 已推送 master。[四目标常规构建](https://github.com/nanashiwang/Xboard/actions/runs/45059868348)通过，发布步骤按 push 事件跳过。[运行镜像](https://github.com/nanashiwang/Xboard/actions/runs/45059868289)构建通过，[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/45060324274)确认实际镜像为同一提交。主、备 API 健康检查返回 200，未登录 POST 充值均返回 401。真实浏览器预览用模拟收款将余额从 5.00 元增加到 35.00 元；独立的 macOS 钥匙串测试验证了最近旧条目的选取、其他条目的排除及清理。

用户已有 Developer ID 并将配置到发布环境。核对仓库 Secrets 时仍缺 `APPLE_CERTIFICATE` 和 `APPLE_CERTIFICATE_PASSWORD`。0.1.26 签名包、正式跨版本钥匙串验证、Release 和下载同步待完成，当前最新公开版本为 0.1.25。

<a id="config-integrity-20261123"></a>

## 2026-11-23 桌面订阅配置完整性

用户再次反馈“配置完整性校验失败，请重试”。本机已登录的 macOS 0.1.23 在首页手动更新后显示“订阅已更新”，节点列表可读。原失败响应未留存。复现了旧版对弱 ETag 的误报；缺头时旧版也无法核对摘要。

0.1.25 在下载和条件刷新两条路径支持弱 ETag。缺头时向同一账号服务请求配置元数据，仅接受 SHA-256 与收到的正文或本地原文相符的配置。下载按块执行 4 MiB 限制，保留原始 UTF-8 字节。回归覆盖错误摘要、无缓存 304、含 BOM 与 CRLF 的配置。本地原生测试 74 项通过、2 项忽略，前端 91 项与发行脚本 17 项通过，前端生产构建和笔记检查通过。服务端配置回归 3 项 / 25 个断言通过。

修复 `30888fd` 与下载清单 `2055ab7` 均已推送 master。首次发布任务和失败重跑均在 Windows 家宽内核集成测试启动时超时；同一提交的常规构建和[新的四目标发布任务](https://github.com/nanashiwang/Xboard/actions/runs/45055951930)完整通过。[0.1.25 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.25) 的 21 项附件、[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/45056764665)、[官网部署](https://github.com/nanashiwang/Xboard/actions/runs/45057203872)和[双源整包及更新签名验收](https://github.com/nanashiwang/Xboard/actions/runs/45057114586)均已核实。已回读两个更新源与五款安装包链接。按用户选择，本机保留 0.1.23 登录，修复版的本机升级及重新登录未执行。[订阅复核决定](./.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

<a id="proxy-enroll-live-20261123"></a>

## 2026-11-23 英国家宽 10 端口生产上架

[功能提交](https://github.com/nanashiwang/Xboard/commit/b1ecd6ed134cd94daf82aa18defefabc0890b3d8) 已推送 master。[面板部署](https://github.com/nanashiwang/Xboard/actions/runs/45051509865)后，后台出现添加入口。已按管理员确认的供应商线路登记英国固定出口。在新机实际执行面板生成的命令，十个公网端口和十个第一阶段监听就绪。已有 sing-box 的 PID 和活动状态与部署前一致。[部署边界](./.agents/notes/implemented/feature/2026-11-23-proxy-host-enrollment.md)

首次验收的直连探测失败，库存保持停售。复测从第一阶段使用两种协议及两个 HTTPS 检测源抽查三个端口，出口均与登记 IP 一致。第二次完整验收通过十个端口 HTTP/SOCKS5 的直连、桌面路径和错密拒绝。测试授权全部撤回后，生产看板显示三台出口共 30 个端口，2 个既有有效订阅、28 个可售。上架未创建客户订单。实际运营商住宅属性由管理员确认。

本地 PHP 98 项 / 599 个断言、家宽看板和代理前端 12 项、桌面原生 73 项通过（2 项忽略），浏览器走通登记表单、命令展示及验收操作。[代理 CI](https://github.com/nanashiwang/Xboard/actions/runs/45051130758)、[四平台构建及 Release](https://github.com/nanashiwang/Xboard/actions/runs/45051168452)、[官网文件同步](https://github.com/nanashiwang/Xboard/actions/runs/45052319800)、[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/45052668777)、[双源分发与签名验收](https://github.com/nanashiwang/Xboard/actions/runs/45052510467)均通过。0.1.24 共 21 项附件，两份更新索引及主备下载页五款安装包均已回读。

### 家宽部署版本 0.1.24 分发

[四平台发布构建](https://github.com/nanashiwang/Xboard/actions/runs/45051168452)完成后核对 21 项附件、大小及 SHA256。将新包和更新索引纳入官网下载清单，保留旧文件。站点同步及英国出口验收结果见本页后续记录。

<a id="proxy-enroll-20261123"></a>

## 2026-11-23 家宽出口登记、安装命令及验收

用户希望新机像普通节点一样自助部署。原库存、安装器和桌面均只识别两台美国出口。新增管理员登记、限时安装码、第一阶段固定映射及单机验收，十端口撤回测试授权后才接单。[方案及边界](./.agents/notes/implemented/feature/2026-11-23-proxy-host-enrollment.md)

本地 PHP、前端、Rust、Python 和工作流检查记录于本次提交。英国机器 Ubuntu 24.04、网卡及公网实际出口已核对。提交时生产上架、四平台 Release 和分发待验证。

<a id="remove-extension-machine-20261123"></a>

## 2026-11-23 移除已停用的拓展转发登记 SID 21

用户要求确认「拓展转发｜第一阶段服务器」是否还有用途，闲置即可移除。第一阶段主机 143.203.200.5 上的专用拓展进程已停止，原 37001–37041 端口均无监听。共享入口仍承载自建线路。范围见[第三方线路退役决定](./.agents/notes/implemented/simplification/2026-11-22-retire-third-party-routes.md)。

北京时间 01:13:13，[生产清理](https://github.com/nanashiwang/Xboard/actions/runs/45048164841)在完成 SQLite 私有备份及完整性检查后，仅删除 SID 21 的面板登记。写事务复核了名称、地址和禁用状态，原 41 对节点均已退役，且无存续节点或入口监控引用该机器。提交后用独立只读连接确认机器总数从 9 降至 8，13 条节点 ID 与上一轮清单一致，入口监控仍使用 SID 17。操作前后从跳板本机复测，Nginx、WireGuard 运行，HTTPS 健康页均返回 200。检查覆盖入口健康，本轮未逐条测量出口。

运维提交 `22c5b60` 已推送 master。83 项本地运维测试、工作流语法及笔记检查通过。[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45048162353)、[笔记 CI](https://github.com/nanashiwang/Xboard/actions/runs/45048162312)、[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45048162310)均成功。本次执行面板数据清理，应用沿用现有版本，无新 Release。

<a id="prune-cn2-windows-20261123"></a>

## 2026-11-23 移除七云美国 CN2 和 Windows 机器登记

用户确认两台机器已无用途，要求从服务器管理移除。沿用[退役机器清理决定](./.agents/notes/implemented/simplification/2026-11-22-remove-retired-node-rows.md)和既有备份流程。事务内复核身份、到期备注、心跳和负载历史，检查节点、入口、探针、代理库存以及独享出口的启用、备用和分配状态。

北京时间 00:43:48，[生产清理](https://github.com/nanashiwang/Xboard/actions/runs/45045431420)在备份完整性校验通过后删除 SID 15（154.44.1.123）与 SID 16（216.36.124.7）。独立只读连接回查两个 SID 均已消失，机器总数由 11 降至 9，节点 ID 与上轮生产清单的 13 条逐项一致。清理范围仅含面板机器登记及其级联负载历史。

运维提交 `acfd1b9` 已推送 master。本地 81 项运维测试、工作流语法与笔记检查通过。[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45045429688)、[笔记 CI](https://github.com/nanashiwang/Xboard/actions/runs/45045429657)、[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45045429744)均已完成。本次沿用现有应用版本，无新 Release。

<a id="retire-qiyun-hk-20261123"></a>

## 2026-11-23 退役七云香港机器与香港01

用户确认移除上一轮保留的香港机器和对应节点。[退役决定](./.agents/notes/implemented/simplification/2026-11-23-retire-qiyun-hk.md)限定七云香港 SID 3、公开节点 #325「香港01｜1×」、后端 #338，以及面板的探针和入口监控映射。跳板主机与服务商实例不在此次面板操作范围内。

北京时间 00:34:54，[生产运维](https://github.com/nanashiwang/Xboard/actions/runs/45044552451)完成 SQLite 私有备份与完整性检查。00:34:55 删除三个登记并从只读连接回查，剩 11 台机器、13 条节点记录。[独立生产清单](https://github.com/nanashiwang/Xboard/actions/runs/45044764804)确认其余 13 条节点配置与退役前逐项一致，四档普通权限组各有 5 条公开线路，NAS 探针 1 的 6 个剩余节点及预期出口一致，原独享绑定仍有 1 个。旧客户端在刷新订阅后移除香港选项。

[生产代理验收](https://github.com/nanashiwang/Xboard/actions/runs/45044714155)用现有监控身份分别通过 #322、323、324、354、356、358 访问 HTTPS 并核对出口 IP，六条线路的 UDP DNS 查询也均通过。客户端订阅界面未另行操作。

运维提交 `0953817` 已进入 master，生产执行修订为其后继 `8d08ae7`。本地 79 项运维测试及工作流校验通过；[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45044508818)、[笔记 CI](https://github.com/nanashiwang/Xboard/actions/runs/45044508794)、[双架构镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45044508846)成功。面板数据清理沿用现有应用版本，无新 Release。

<a id="prune-machines-20261123"></a>

## 2026-11-23 清理七云退役机器登记

用户要求删除服务器管理里已经闲置的记录。美国 SID 4–11 曾承载的节点已在 11 月 22 日退役。[原清理决定](./.agents/notes/implemented/simplification/2026-11-22-remove-retired-node-rows.md)

北京时间 00:24:36，[生产运维](https://github.com/nanashiwang/Xboard/actions/runs/45043661004)完成 SQLite 私有备份及完整性检查。写事务核对 8 台机器的 SID、IP、到期备注和最后上报，确认没有节点、入口监控、探针预期出口、在用独享出口或家宽代理库存引用后删除。提交后以单独的只读连接回查，机器总数由 20 降至 12，SID 4–11 均已消失。操作仅涉及 Xboard 登记及关联负载历史；云主机和 CPA 服务由原环境管理。

[独立生产清单](https://github.com/nanashiwang/Xboard/actions/runs/45043761316)仍有 15 条节点记录。香港 SID 3 的最后心跳为 11 月 12 日 02:24:27，后端 #338 仍启用，公开节点 #325「香港01｜1×」仍引用它并展示给权限组 1–6。NAS 探针 1 于 11 月 23 日 00:24:42 记录该线路掉线，成功次数为 0。保留该机器，以便恢复线路或单独办理退役。

运维提交 `193db7d` 已推送 master。76 项本地运维测试通过，覆盖保留引用、事务回滚与重复执行。工作流语法及笔记校验通过。[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45043647691)、[笔记 CI](https://github.com/nanashiwang/Xboard/actions/runs/45043647684)和[双架构镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45043647764)成功。本次配置清理沿用现有应用版本，无新 Release。

<a id="admin-node-lines-20261122"></a>

## 2026-11-22 节点管理按线路显示

管理员反馈自建入口和隐藏后端各占一行，辨认和编辑费时。按 `parent_id` 关联后默认显示入口，详情列出后端和共用后端的其他入口。可切换全部记录，搜索及筛选覆盖后端，编辑排序时展示完整顺序。[分组决定](./.agents/notes/implemented/feature/2026-11-22-admin-node-line-groups.md)

原管理分发包构建、两处安装脚本语法检查、15 项浏览器会话与线路分组测试通过。Playwright 使用退役后的 15 条记录结构和本地测试接口验收：默认 7 行、日本后端提交 #353、美国同名别名提交 #348、按线路全选批量操作的 7 个入口 ID、排序保存的 15 个 ID、后端名称搜索及 390 像素手机视图的后端编辑。另验证机器 #18 筛选直达后端 #353，拖拽调整入口顺序后完整保存 15 条记录。

实现提交 `4d08985` 已推送 master。[网站检查](https://github.com/nanashiwang/Xboard/actions/runs/45034717998)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/45034717966)、[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/45034718003)通过。[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/45035084879)记录的版本提交一致，服务健康。生产管理页入口清单及 JS 与本地浏览器验收产物一致，公网健康接口协议为 1。实际编辑和批量保存使用本地测试接口。[网站版本 web-20261122-4d08985](https://github.com/nanashiwang/Xboard/releases/tag/web-20261122-4d08985) 的镜像清单、验收文件和校验和已下载核对。

<a id="retire-third-party-routes-20261122"></a>

## 2026-11-22 退役全部第三方线路

[生产清单](https://github.com/nanashiwang/Xboard/actions/runs/45030792263)有 97 条记录，其中 82 条属于机器 21 的 41 对拓展节点。入口机复核有 9 个拓展监听，四档订阅按组可见 6/6/8/15 条。用户要求移除整个拓展组。[退役决定](./.agents/notes/implemented/simplification/2026-11-22-retire-third-party-routes.md)

本地运维 73 项、独享与探针 73 项 / 488 断言通过。按生产元数据预演删除 82 条。入口机已私有备份 Nginx 原片段、专属服务与规则。核对标记区段的 41 个回环目的后移除并重载，等待一个上报周期，再停止拓展进程及其专用服务。原有 9 个拓展监听清零，8 项专用限速和独立防火墙表已清理。对旧配置中的 41 个路径逐项发起 WebSocket 握手，全部返回 HTTP 404。自建入口 Nginx、WireGuard 运行，健康地址响应与操作前一致。

提交 `5a6664b` 已推送 master。[生产操作](https://github.com/nanashiwang/Xboard/actions/runs/45031499604)核验 SQLite 备份，删除清单上 82 条登记，停用机器 21 和保护定时器。[独立回读](https://github.com/nanashiwang/Xboard/actions/runs/45031570607)确认仅余 15 条，保留节点字段逐项一致，四档普通组均可见 #323、324、325、354、356、358。固定池 #14 原有一个绑定，NAS 七条监控映射一致且心跳更新。上述结果是配置与旧入口撤销验收，本轮未对六条自建出口逐条测速。数据库备份位于面板宿主 `/root/xboard-backups/retire-upstream-nodes/`，入口局部备份位于 `/root/retire-extension-x2zuhql7/`。

[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45031495486)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/45031495484)和[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45031495461)通过。本轮为节点和入口配置退役，未切换应用镜像或另发网站版本。

<a id="prune-retired-nodes-20261122"></a>

## 2026-11-22 清理节点管理中的退役记录

用户要求直接删除无用途的节点。[生产只读清单](https://github.com/nanashiwang/Xboard/actions/runs/45028853706)共 135 条。38 条旧自建记录已同时停用、隐藏且权限组为空。32 对撤下的第三方线路仍由保护器管理，9 对第三方线路仍配置下发。另有 15 条自建记录服务现有入口、后端、固定别名及监控。独享出口 #14 当时有 1 个绑定。[清理决定](./.agents/notes/implemented/simplification/2026-11-22-remove-retired-node-rows.md)

运维脚本先备份再锁库，核实身份及引用后删除。用生产清单预演得到 135 → 97。本地运维 71 项、独享与探针 73 项 / 488 断言通过。

提交 `e8e3d39` 已推送 master。北京时间 21:47:46 SQLite 备份完整性校验通过，21:47:47 [生产清理](https://github.com/nanashiwang/Xboard/actions/runs/45029334594)删除 13 个旧入口、13 个后端和 12 个独享别名。[独立回读](https://github.com/nanashiwang/Xboard/actions/runs/45029453153)确认剩余 97 条与清理前的保留集合一致，父节点均可解析，独享池 #14 的原绑定、七条 NAS 节点及其预期出口一致。验证覆盖生产配置，未逐条测试网络连通性。历史统计按原 ID 保留，退役节点的名称可从备份追溯。恢复时只回填本次删除的节点及相应旧引用，避免覆盖新增订单或用量。

[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/45029331229)、[决策笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/45029331308)和[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45029331208)通过。本次仅执行数据清理，未切换应用镜像或发布新网站版本。

<a id="retire-panel-probe-20261122"></a>

## 2026-11-22 退役面板服务器拓展线路探针

用户指定删除节点质量页下方的面板探针。生产运维入口先备份数据库，再停止并取消专用服务自启，在事务内核对探针名称、位置及独享出口引用，清理登记及其历史。NAS 与探针 2 共用监控账号。[退役决定](./.agents/notes/implemented/simplification/2026-11-22-retire-extension-probe.md)

本地验证通过：运维回归 66 项，定向退役测试 3 项（含重复执行、误选保护与失败回滚），探针接口 18 项 / 106 断言。提交 `7b12269` 已推送 master。[生产操作](https://github.com/nanashiwang/Xboard/actions/runs/45027991096)已核验 SQLite 备份，21:32:29（北京时间）删除探针 2 后，面板采样服务为 disabled/inactive，探针登记仅余 NAS #1（7 条线路）。NAS 于 21:33:53 通信、21:34:00 产生新线路样本，线路保护定时器为 active。[运维回归](https://github.com/nanashiwang/Xboard/actions/runs/45027965381)、[决策笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/45027965591)与[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/45027965378)成功。本次仅执行生产运维，未切换应用镜像或发布新网站版本。

<a id="probe-copy-20261122"></a>

## 2026-11-22 节点质量页移除刷新说明

按用户反馈移除成功加载后的常驻刷新说明，空状态行收起。自动刷新仍为 30 秒，探测位置筛选、更新时间及错误提示沿用原逻辑。[页面脚本](./public/assets/node-probes.js)与[入口](./resources/views/node-probes.blade.php)使用新资源版本。脚本语法检查、正常加载 / 刷新失败 / 定时恢复三种状态验证及探针 PHP 18 项 106 断言通过。[节点探针检查](https://github.com/nanashiwang/Xboard/actions/runs/45025520928)及同提交各项 CI 通过；[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/45025520934)、[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/45026171153)均成功，部署修订与 `4804892` 一致。生产 v6 JS/CSS 与提交逐字节相同，对线上脚本执行合成成功、失败和恢复验证通过。[网站 Release 20261122-4804892](https://github.com/nanashiwang/Xboard/releases/tag/web-20261122-4804892)三个附件已下载核验。

<a id="retire-us-plan-20261122"></a>

## 2026-11-22 下架美国独享家宽IP

用户确认停卖旧固定出口套餐并移除空面板。官网下架前可见四档普通套餐及旧套餐 #5。[处理决定](./.agents/notes/implemented/simplification/2026-11-22-retire-us-dedicated-plan.md)要求核对待支付、开通中订单及有效用户，保留既有订单、端口和节点。已验证下架与等待锁的旧购买请求互斥；不再显示三项销售开关已关且无订阅、无占位的计划。PHP 130 项 774 断言、前端 8 项、运维 66 项通过。

代码 `10b8d38` 已推送 master。[订单回归](https://github.com/nanashiwang/Xboard/actions/runs/45021424179)及其余 CI 通过，[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/45021424194)构建成功，[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/45021756167)运行修订匹配且容器 Healthy。[下架操作](https://github.com/nanashiwang/Xboard/actions/runs/45021930568)在事务内核对有效订阅、待支付及开通中订单均为 0，保留 4 笔订单，关闭三项销售开关。北京时间 2026-11-22 20:24 的[独立回读](https://github.com/nanashiwang/Xboard/actions/runs/45022075594)显示旧套餐已从看板消失，20 个代理端口中有 2 个有效、18 个可售；两个共享节点分别有 19、19 人获授权。分别请求官网和桌面客户端公开目录，均只含原四档普通套餐。1366px、390px 的本地管理员页面实测在刷新后收起旧套餐，代理及共享节点继续展示。公开 JS/CSS 哈希核对通过。[网站 Release 20261122-10b8d38](https://github.com/nanashiwang/Xboard/releases/tag/web-20261122-10b8d38)三个附件已下载核验。

<a id="proxy-capacity-20261122"></a>

## 2026-11-22 管理员家宽订阅与容量增加代理库存

用户反馈已售家宽代理在管理员看板缺失。原接口只查独享分配和共享授权；现从主机、端点及持有人状态读取独立代理库存，按 IP 对账，并沿用现有侧栏、管理员权限和刷新周期。多端口买家跨 IP 去重，续费沿用原占用，到期保留、受限账号、不可售空位分别显示。[统计决定](./.agents/notes/implemented/feature/2026-10-30-residential-capacity-dashboard.md) · [后端回归](./tests/Feature/Dedicated/ResidentialCapacityTest.php) · [前端回归](./tests/Frontend/residential-capacity.test.cjs)

本地 PHP 回归 128 项、757 个断言通过，前端 7 项通过。Playwright 使用隔离数据库的测试管理员，在 1366px 和 390px 的真实管理页面刷新，均显示 1 位买家、2 个有效端口、18 个可售端口；手机表格可横向滚动，页面无横向溢出。本地部署检查验证匿名 403、HTTP 静态资源摘要和逐 IP 库存对账。

代码 `21a3868` 已推送 master，[家宽回归](https://github.com/nanashiwang/Xboard/actions/runs/45019033338)、[看板与订单回归](https://github.com/nanashiwang/Xboard/actions/runs/45019033394)及同提交其余检查通过。[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/45019033297)构建成功，[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/45019423539)核对运行修订且容器 Healthy。[生产只读验收](https://github.com/nanashiwang/Xboard/actions/runs/45019589983)于北京时间 2026-11-22 19:54 核对 2 个出口、20 个端口，2 位有效买家持有 2 个有效端口，新购预留 0，当前可售 18。每个出口的状态分项之和等于总端口，匿名请求返回 403，公开域名 JS/CSS 的 SHA-256 与提交一致。[网站 Release 20261122-21a3868](https://github.com/nanashiwang/Xboard/releases/tag/web-20261122-21a3868) 的镜像清单、验收文件和摘要清单已下载并核验。生产验收使用只读服务与 HTTP 资源检查，登录后页面交互在本地隔离管理员环境验证。

<a id="residential-allocation-20261122"></a>

## 2026-11-22 家宽新购优先分配不同公网 IP

用户反馈两台线上家宽服务器各有十个端口，希望同一账号购买第二个代理时优先获得另一个公网 IP。原逻辑只按端点 ID 选取，可能在同一 IP 连续预留。新购在原商品锁内优先选择本人持有端口数最少的可售 IP，同数按端点 ID 分配。未持有的可售 IP 优先，其他 IP 缺货、停用或心跳过期时可复用当前 IP。过期保留归属的端口仍计入，续费使用原端点。见[销售决定](./.agents/notes/implemented/feature/2026-11-18-residential-proxy-sales.md)及[销售回归](./tests/Feature/ResidentialProxy/ResidentialProxyTest.php)。

本地家宽、支付和独享资源回归通过 92 项、528 个断言，包括连续四单、其他买家的端口、库存预留、续费与六人并发抢三席。生产验收使用临时买家在同一数据库事务中执行两笔余额购买并验证续费，再整体回滚。代码 5f57e3a 已推送 master。[家宽 CI](https://github.com/nanashiwang/Xboard/actions/runs/44930730874) 与[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/44930730919)构建成功。[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/44931105601)确认运行修订相同，账户健康接口返回预期协议。线上同一临时账号的两笔购买依次获得 216.36.108.173 和 192.204.56.29，再续费命中原端点，所有临时数据随事务回滚。[生产分配验收](https://github.com/nanashiwang/Xboard/actions/runs/44931287920)通过。[网站 Release 20261122-5f57e3a](https://github.com/nanashiwang/Xboard/releases/tag/web-20261122-5f57e3a) 已发布，镜像清单、验收记录和 SHA256SUMS 三个附件已下载并核对摘要。官网与既有客户端均使用这项服务端规则。

<a id="residential-stage1-20261122"></a>

## 2026-11-22 家宽经第一阶段直达已购 PX

用户明确要求购买家宽本身即可连接。0.1.17 会在普通订阅不可用时尝试直拨，有普通订阅时还可能经过普通出口。0.1.18 从已购资产建立固定路径「客户端 → 第一阶段 → PX → 网站」。入口和 PX 间逐端口校验证书，终端原有认证和租约生效。[决定](./.agents/notes/implemented/architecture/2026-11-22-residential-stage1.md)

两台 PX 各新增独立转发服务，第一阶段 nginx 配置检查与健康页通过，20/20 个上游 TLS 监听通过入口的证书验证。开发机一次独立 WSS 握手超时，随后原生桥的生产 PX-1 认证协商、关闭连接测试通过；客户端仅在发送业务数据前重试握手。未使用客户凭据。固定内核回归覆盖两种协议和握手重置。原生 69 项通过、2 项默认忽略，其中生产认证协商另行运行通过。前端 82 项、桌面脚本 17 项及本机 macOS 应用构建通过。本地 PHP 86 项、端口与限速 6 项、网页面板 4 项通过。[生产无普通套餐账号验收](https://github.com/nanashiwang/Xboard/actions/runs/44928207580)用临时测试账户取得 PX-3，HTTP 及 SOCKS5 均查到 216.36.108.173，Google 返回 204，错误凭据被拒绝，普通流量计数为零。清理临时授权、订单和账户后，旧凭据无法再访问。PX-1 的客户凭据未参与测试。开发机绑定物理 Wi-Fi，绕开系统代理及 TUN，直拨第一阶段并校验 TLS 主机名，PX-1 的 HTTP 407 和 SOCKS5 认证协商各测 12 次。共 21 次首次成功，3 次首次超时后重试成功，24/24 次到达原认证端口。未复现 11 月 21 日原用户的 Windows 网络。修正管理脚本 ShellCheck 对 PHP 字符串的提示后，[部署管理检查](https://github.com/nanashiwang/Xboard/actions/runs/44928546040)通过。代码 3d24eaa 已推送 master，[四平台构建和发布](https://github.com/nanashiwang/Xboard/actions/runs/44928472066)成功，[0.1.18 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.18)有 21 个附件。[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/44929334811)完成，主站与 Hub 四平台公开索引摘要一致于对应 Release 附件，五个主站安装包的范围请求和总大小均已核对。Cloudflare Pages 已发布 2d7acc28-28b1-4118-8112-2f39adfc9f5c。[分发验收](https://github.com/nanashiwang/Xboard/actions/runs/44929621170)逐个核对全部 21 个 Release 附件、Hub 的 7 个完整安装包／更新包与 2 份恢复数据，并验证四平台更新签名和入口签名。[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/44929682085)使用分发清单提交 b362d52 的镜像，官网 /clients 已展示 0.1.18。该清单提交后已从 GitHub 回读 README 和进展；最终验收记录随本提交推送 master。

<a id="residential-relay-20261122"></a>

## 2026-11-22 家宽代理经普通线路中转

用户反馈 Windows 0.1.16 在 11 月 21 日晚直拨 PX-1 时 HTTP 重置、SOCKS5 间歇可用；经普通线路后 Google 正常，出口与已购 IP 相同。代码确认旧版停止普通线路再直拨，首次 204 后显示成功，首页复检却只取普通内核。开发机默认路由与单独绑定物理 Wi-Fi（绕过本机 TUN）各做三轮无凭据握手，均收到 HTTP 407 / SOCKS5 用户名密码协商，无法定位用户网络上的重置点。

0.1.17 改用本人普通订阅中转，优先当前节点，最多验证三条完整路径，查到已购 IP 并通过 Google HTTPS 204 后才启用系统代理。仅普通订阅明确不可用时尝试独立直连。取舍及验证见[家宽中转决定](./.agents/notes/implemented/bug-fix/2026-11-22-residential-relay.md)。

本地原生 69 项通过、1 项手动测试忽略；包括固定内核的 HTTP、SOCKS5 双跳实测。前端 79 项和脚本 17 项通过，生产前端构建通过。用户本人 Windows 网络、已购账号的长期使用与实际 Google/ChatGPT 登录仍待复验。代码 ef40268 已推送 master。[四平台构建及发布](https://github.com/nanashiwang/Xboard/actions/runs/44924275942)全部成功，[0.1.17 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.17) 已公开，回读 21 个附件。本地 macOS 应用打包成功。官网下载专项首次 CI 有四项断言仍固定为历史 0.1.14，改为读取发布索引后本地 16 项通过。[官网下载同步](https://github.com/nanashiwang/Xboard/actions/runs/44925076921)与[分发验收](https://github.com/nanashiwang/Xboard/actions/runs/44925173572)成功。主更新源和 Hub 均回读到 0.1.17 正确摘要，21 个 Release 附件、7 个 Hub 完整包、2 个恢复 JSON 及双路径签名通过。Hub 生产部署 737d6f63-5554-4c41-a400-5dc0d965f98b。下载清单 ae3547a 已推送 master，[官网下载 CI](https://github.com/nanashiwang/Xboard/actions/runs/44925032786)通过。主站旧 /clients HTML 实读仍链接 0.1.15，本次发布入口为应用内更新、Hub 或 GitHub Release。

用户进一步询问第一阶段是否直接转发家宽。按已有主机密钥只读检查，入口机解析 node.lumavia.fyi 到 143.203.200.5，Nginx active、TCP 443 已监听，wg-vpn-stage1 存在。启用的 Nginx 配置中有 16 个不同的 10.79.0.x 隧道后端与 41 个扩展回环目标，包含保留配置，数量不能当作在售节点数。家宽端口 20001–20010 本机监听和 Nginx 上游均为零，未发现该端口的 DNAT/redirect。入口到 PX-1 公网地址走普通路由并收到了 SOCKS5 用户名密码协商响应。未使用客户凭据。

0.1.17 的家宽下一跳取决于所选普通线路。经第一阶段的自建线路先到普通后端，再由后端拨家宽端点；单买家宽目前仍尝试直拨。若要让家宽用户固定经第一阶段直达已购端点，需要新增面向家宽资产的鉴权和受限映射。这是待决定的架构方案，本轮没有更改生产转发。

<a id="desktop-release-023"></a>

## 2026-11-23 卡皮巴拉 0.1.23 钱包与跨端余额抵扣

用户希望桌面钱包与官网联动。钱包显示本人消费余额及近 10 笔使用余额的套餐订单，从网页创建或取消订单后，返回桌面钱包可读到同一余额。余额足够时确认开通，不足时补差额。隔离账户已验证网页与桌面双向下单、取消、余额抵扣和返还。[购买与钱包决定](./.agents/notes/implemented/feature/2026-10-25-capybara-store.md)。商店接口 10 项/99 个断言，Desktop API 共 89 项/995 个断言（1 项跳过）。浏览器 1180×780 与 760×620 已验证余额与取消退回。前端 91 项、脚本 17 项与原生 72 项通过，原生 2 项忽略。本机 Mac 完成应用打包。代码 `edb9d42` 已推送 master。[四目标发布构建](https://github.com/nanashiwang/Xboard/actions/runs/45046264603)通过，[0.1.23 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.23) 共 21 项附件。[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/45046927064)、[分发验签](https://github.com/nanashiwang/Xboard/actions/runs/45047059404)与[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/45047380131)均已通过，官网及 Hub 的五款安装包链接、两个更新索引的版本与摘要均已回读。生产主备钱包接口均向匿名请求返回 401。扣款与退回经隔离测试账号验证，生产验收未发起付费订单。

<a id="desktop-release-022"></a>

## 2026-11-22 卡皮巴拉 0.1.22 套餐页预取与切页保留

用户反馈每次进入套餐页都要重新加载。取得会话状态后使用原有公开目录或本人商店接口预取，返回时直接显示已有卡片；超过一分钟后在后台核对，读取失败在页面可见时每 15 秒重试。账号切换清理私人数据，迟到的目录不会覆盖新订单。主导航往返、慢响应、下架、换号、重试及订单并发已覆盖。89 项前端、17 项脚本、72 项原生测试及生产前端构建通过，原生有 2 项忽略。[购买决定](./.agents/notes/implemented/feature/2026-10-25-capybara-store.md)。本机 Mac 完成应用打包。线上主备公开目录均返回相同的 4 档套餐。代码 `f0a6d13` 已推送 master。[四目标发布构建](https://github.com/nanashiwang/Xboard/actions/runs/45043927720)通过，[0.1.22 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.22) 共 21 项附件。[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/45044511568)、[分发验签](https://github.com/nanashiwang/Xboard/actions/runs/45044595836)与[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/45044868934)均已通过，官网及 Hub 的五款安装包链接、两个更新索引的版本与摘要均已回读。

<a id="desktop-release-021"></a>

## 2026-11-22 卡皮巴拉 0.1.21 账号同步提示

用户反馈偶发同步横幅频繁打断首页。已验证入口由 30 秒改为复用 120 秒，单入口探测由 3 秒延长至 6 秒。最近成功读取套餐后，90 秒内的暂时网络失败沿用已有状态；首次失败、明确拒绝及已越过套餐有效期立即提示。新建连接仍需在线核验。84 项前端、17 项发布脚本、72 项原生测试及前端生产构建通过，原生套件有 2 项忽略。[入口与提示决定](./.agents/notes/implemented/architecture/2026-11-03-client-hub-recovery.md)。同一模拟入口延迟 4 秒响应，0.1.20 的原生探测在 3 秒时失败，0.1.21 在 4 秒时通过。本机 macOS 应用打包成功。代码 `da88d03` 已推送 master。[四目标发布构建](https://github.com/nanashiwang/Xboard/actions/runs/45042114887)通过，[0.1.21 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.21) 共 21 项附件。[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/45042935085)、[分发验签](https://github.com/nanashiwang/Xboard/actions/runs/45043096211)与[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/45043321189)均已通过，官网及 Hub 的五款安装包链接、两个更新索引的版本与摘要均已回读。

<a id="desktop-release-020"></a>

## 2026-11-22 卡皮巴拉 0.1.20 分流面板文案

按用户反馈移除规则模式说明和系统代理适用范围提示，规则模式下省去空段落。已运行前端、发布脚本和原生测试，生产前端构建中已核对两句文案均未出现。代码 `6a5c382` 已推送 master。[四目标发布构建](https://github.com/nanashiwang/Xboard/actions/runs/45001614118)通过，[0.1.20 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.20) 共 21 项附件。[主站同步](https://github.com/nanashiwang/Xboard/actions/runs/45002125280)、[分发验签](https://github.com/nanashiwang/Xboard/actions/runs/45002270817)与[下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/45002546739)均已通过，官网及 Hub 的五款安装包链接、两个更新索引的版本与摘要均已回读。

<a id="desktop-account-check-20261122"></a>

## 2026-11-22 下午 Mac 账号同步提示

用户反馈「暂时无法同步账号」。0.1.19 的后台每 30 秒尝试同步，查询本人套餐前先选择可信账号入口。已验证入口的检查结果可复用 30 秒，重新预检时主、备各有 3 秒取得规定的健康响应；两处均失败时当前尝试会提前返回。普通节点连通检查另走本地内核。客户端同步成功会更新成功时间并清除账号同步错误，流量耗尽或套餐到期有单独状态。[入口检测](./desktop/capybara/src-tauri/src/entries.rs) · [账号同步](./desktop/capybara/src-tauri/src/main.rs)

- 实机开始观察时首页已显示已连接，最后成功同步在 16:04。点击一次「立即同步流量」后继续观察，后续自动同步时间先后推进到 16:05、16:06。
- 使用相同版本的原生 HTTP 客户端构造和健康检查函数、按主备顺序独立测试 8 轮，7 轮主站成功，1 轮主备各约 3.00 秒均失败，下一轮主站 2.39 秒成功。放宽观察时限，两入口分别请求 8 次；主站 7 次返回正确的 200 健康响应（2 次超过 3 秒），1 次在完成 TLS 前超时；备用站 8 次均为正确响应，其中 5 次超过 3 秒。
- 不携带用户凭据访问两个套餐接口，各两次均获得预期的 401。已登录账号能否正常读取以首页成功同步时间为准。同期经美国02的独立 Google 204 检查首次 TLS 出错，第二次成功。这两类检测使用不同请求。系统仍有第三方隧道，本次没有切换线路或代理。原提示没有对应的逐请求错误记录，不能将某个探针样本当作原始失败。

<a id="desktop-check-1511-20261122"></a>

## 2026-11-22 15:11–15:15 Mac 首页连接复检

用户反馈 0.1.19 首页显示「连接需要检查」。复现时为规则模式，美国02负责检测域名。客户端的普通连接检查显式经过本地内核，请求 gstatic 的 HTTPS 204，整体限时 12 秒。发送请求失败时首页保留错误；后台快照只检查进程，已连接时切换普通节点也不会重新执行该检查。[检测实现](./desktop/capybara/src-tauri/src/engine.rs) · [状态与手动复检](./desktop/capybara/src-tauri/src/main.rs)

- 原警告仍在时，明确指定卡皮巴拉本地代理请求同一个地址，4/4 返回 204，用时 2.88–3.85 秒；另一个 Google 204 地址也通过 4/4。点击首页「连接检测」，约 3.8 秒显示已连接，随后同一节点再点六次，六次结束时均显示已连接。
- 同时有 Shadowrocket 隧道，系统有效 HTTP/HTTPS 代理属于 Shadowrocket，Wi-Fi 服务代理指向卡皮巴拉。分别对同一公网入口 IP 建立连接并校验证书，物理 Wi-Fi 与默认路由各 5/5 收到入口 HTTP 响应。从开始连接到 TLS 完成分别为 0.59–1.79 秒、1.47–3.24 秒。根路径返回 404，入口样本只计握手及响应，不计为出口验证。
- 本次确认警告可滞后于线路恢复。客户端对最初的请求只保留统一错误文案，缺少该笔请求的底层错误和两端关联记录，其具体失败阶段未知。现场保留用户原有线路及系统代理设置，未变更客户端代码或发布新版本。

<a id="desktop-release-019"></a>

## 2026-11-22 客户端 0.1.19 测速与订阅更新

针对同一订阅在 Mac 上的首项反馈和整批耗时，入口 TCP 按地址端口合并，HTTPS 只测实际节点，两组各限六路并发。系统返回保留虚拟地址时显示“无真实地址”。已应用配置通过认证条件请求复核，摘要匹配且内核仍有效时跳过重载。旧版实测在下节，未把协议差异或旧版用时写成新版提速幅度。[决定与回归范围](./.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

本地前端 82 项、发布与网页脚本 17 项、原生 70 项通过（另有 2 项默认忽略），生产前端构建与 Apple Silicon 应用打包通过。代码 `80e4688` 已推送 master。[四目标构建和发布](https://github.com/nanashiwang/Xboard/actions/runs/44931719772)成功，[0.1.19 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.19) 公开 21 个附件。[官网同步](https://github.com/nanashiwang/Xboard/actions/runs/44932427531)和[独立分发验收](https://github.com/nanashiwang/Xboard/actions/runs/44932524807)通过。[官网下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/44932739810)完成，两个公开下载页均已列出新版五款安装包。已回读两个公开更新源并与 Release 摘要比对，核验主站五款安装包大小、21 个 Release 附件、Hub 七个完整包、两份恢复文件及四平台更新签名。官网下载页切换时观察到过 502/503，随后直连与本机系统代理各三次均返回 200。推送构建的 Apple Silicon 任务首次下载固定内核时收到 403，同提交的正式构建通过，推送任务重跑结果见[检查记录](https://github.com/nanashiwang/Xboard/actions/runs/44931717579)。

<a id="desktop-latency-subscription-20261122"></a>

## 2026-11-22 Mac 上的 Shadowrocket 与 Capybara 耗时对照

用户反馈同一订阅在 Shadowrocket 上很快出现延迟，Capybara 更新与测速均有迟滞。通过 macOS 辅助功能实际操作已安装的 Shadowrocket 2.2.93 和 Capybara 0.1.16。只比较该订阅的六条真实节点；Shadowrocket 的数字取自这些行的可见更新，Capybara 的首项为进度计数首次增长，整批为恢复“一键测速”。保留原网络环境，当时 Shadowrocket VPN 已连接，系统路由经过 TUN。以下是三轮观测值，单位为秒。

| 操作 | 第 1 轮 | 第 2 轮 | 第 3 轮 |
| --- | ---: | ---: | ---: |
| Shadowrocket TCP 首条新延迟 / 六条更新完成 | 0.42 / 0.53 | 0.37 / 0.87 | 0.28 / 0.49 |
| Capybara HTTPS 首项进度 / 九项完成 | 2.24 / 10.05 | 1.73 / 10.21 | 1.93 / 10.04 |
| Shadowrocket 单独更新该订阅，至该组更新时间写回 | 1.69 | 0.48 | 0.39 |
| Capybara 手动更新，至首页显示“订阅已更新” | 1.22 | 0.95 | 3.08 |

- Shadowrocket 首页当前明确选中 TCP。六条节点都使用同一入口域名和 443 端口。物理网卡直连入口 10 次，TCP 建连 191–201 毫秒，与界面常见约 190–200 毫秒相近。临时改为 CONNECT 后，使用该应用已有的 HTTP gstatic 204 地址，设置界面显示超时 3 秒。首轮 1.72 秒出现第一条结果，4.57 秒六条全部有结果，包含一个超时。第二轮部分旧值未变，无法确认整组完成时刻，未纳入比较。已回读确认测试方式恢复 TCP。
- Capybara 的[测速实现](./desktop/capybara/src-tauri/src/engine.rs)要求通过所选代理访问 HTTPS gstatic 并返回 204。当前六条实际代理，加上自动选择、故障转移及 DIRECT 共九项。[调度器](./desktop/capybara/src-tauri/src/nodes.rs)按名称去重、排序、最多四路并发，每项内核限时 5 秒。[首页](./desktop/capybara/src/nodes.ts)空闲每秒轮询节点状态，检测到测速后每 300 毫秒刷新。
- 使用同一个运行中的 Mihomo 控制器和原 HTTPS 目标，复现现行九项/四并发的三轮整批耗时 12.74、11.06、12.14 秒。改为只测六台真实代理、六路同时开始，三轮均约 5.00–5.04 秒，各轮仍有 2–3 条超时。另用六路并发对齐 Shadowrocket CONNECT 的 HTTP URL 与 3 秒预算，三轮约 3.00 秒结束，每轮仅 2–3 条成功。两种协议栈的成功率仍需分别看待；更快结束可以来自超时。
- 手动订阅更新在[原生运行时](./desktop/capybara/src-tauri/src/main.rs)先获取套餐资格，再下载配置，已过期的入口健康状态或清单会额外触发[选路](./desktop/capybara/src-tauri/src/entries.rs)。[服务端](./app/Http/Controllers/V1/Desktop/ClientController.php)支持条件请求；[客户端](./desktop/capybara/src-tauri/src/account.rs)校验 SHA-256，但未发送上次配置的 ETag。资格有效时即使内容相同，也会请求本地内核重新加载。隔离内核复测同内容热加载及代表性回读，五轮 6–16 毫秒，未包含完整 Rust 调用或锁等待。此次未逐请求归因订阅更新的网络耗时，两款应用的更新结束信号也略有不同。
- 优化优先级：先区分“入口延迟”和“实际可用性”，限制测速队列为真实节点并及时显示每条结果。订阅更新继续核对账号资格，可在已验证的相同配置下使用条件请求并跳过重载。相关[节点交互决定](./.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)保留。本轮只记录实测；未发布客户端、修改系统代理或部署服务。

<a id="friendhosting-20261122"></a>

## 2026-11-22 FriendHosting 三条线路测速超时

北京时间 00:08 起排查用户反馈的日本、荷兰和「罗马」（订阅名罗马尼亚）。三条线路经过同一个 TLS 入口，再经独立 WireGuard 隧道到出口。[接入记录](./.agents/notes/implemented/architecture/2026-10-21-friendhosting-japan-node.md)

| 测点与方法 | 日本 | 荷兰 | 罗马尼亚 |
| --- | ---: | ---: | ---: |
| 本机 Capybara，默认 gstatic 5 秒，11 轮中超时次数 | 3 | 6 | 4 |
| 本机物理网卡直连固定入口，独立 Mihomo 经节点请求 Google / Cloudflare，取得 HTTP 204 次数 | 6/6 | 5/6 | 6/6 |
| 出口机直连上述双目标，各测 IPv4 和 IPv6，取得 HTTP 204 次数 | 20/20 | 20/20 | 20/20 |
| 出口机直测同一公开入口健康页，取得 HTTP 200 次数 | 10/10 | 10/10 | 10/10 |
| 出口到入口隧道平均 RTT，32 字节载荷，16 次 | 118 ms | 136 ms | 172 ms |

- 本机 Capybara 两轮出现三条同时超时。同入口美国对照节点也有 4/11 次超时。独立 Mihomo 保留正确 SNI 和证书校验；荷兰有一次请求约 5 秒后在目标 TLS 握手完成前失败。
- 单独绑定物理网卡并固定入口 IP，访问入口自身健康页 20 次。18 次 HTTP 200，耗时 0.78–3.17 秒；另 2 次 TCP 已连通，TLS 握手等待 5 秒超时。该请求在入口终止，可独立复现客户端到入口这一段的异常。短时样本不足以确定具体丢包位置，或将每次代理超时归于同一原因。
- 三台节点进程运行且后端端口监听正常，WireGuard 有近期握手。32 和 1300 字节载荷每台各发 16 次，两组均全收。节点两小时日志另有管理 WebSocket 8076 拨号超时，尚无证据把这些重连与用户测速失败对应。
- [面板监控账号实际代理验收](https://github.com/nanashiwang/Xboard/actions/runs/44923015577)中，#354、#356、#358 均匹配预期出口并通过 UDP DNS。整项工作流结论为失败，另两条 #325、#392 未连通。
- 进一步定位需要在用户故障时段对照入口侧和用户网络的握手记录。本次未重启服务或部署生产配置。
- 排查记录提交 `bae4393` 已推送 master，README 与进展记录已从 GitHub 回读核对。[笔记校验](https://github.com/nanashiwang/Xboard/actions/runs/44923626814)和推送自动触发的[双架构镜像构建与推送](https://github.com/nanashiwang/Xboard/actions/runs/44923626905)均已通过。本次文档更新未发布 GitHub Release。

### 00:31 从生产面板核对第一阶段

- Xboard 面板主机提供订阅与管理。生产节点记录 #354、#356、#358 的入口均为 `node.lumavia.fyi:443`，面板机解析为 `143.203.200.5`。入口分别映射 WireGuard 对端 `10.79.0.18`、`.19`、`.20`，对应日本、荷兰、罗马尼亚的三个已启用后端。
- 面板机访问入口健康页 10/10 次 HTTP 200，耗时 0.25–0.42 秒。监控账号经每个节点独立建连 4 轮，将实际 HTTPS 出口 IP 与生产后端逐一核对，并查 UDP DNS，12/12 轮均通过。同期本机绑定物理网卡、固定相同入口 IP、保留域名证书校验，12 次有 11 次拿到预期健康响应，1 次在 TLS 阶段用满 5 秒。
- 截至北京时间 00:31:04，NAS 过去 24 小时的独立入口健康请求 1,089 次，1,046 次成功、43 次超时。43 次中有 32 次记录了已完成的 TLS 握手，另 11 次未记录完成 TCP 建连。NAS 入口探测的连接限时 5 秒、总限时 8 秒，客户端节点测速限时 5 秒，两者检测阶段和预算不同。
- 入口最新资源上报距读取 25 秒，Nginx 和 WireGuard 运行，CPU 6.67%。最近一轮到三个后端隧道的探测丢包均为 0%，往返分别约 117、137、172 ms。该快照只覆盖采样时刻。实际使用时三个地区共享客户端到入口的连接路径，各自的新连接仍可能得到不同结果；入口健康检查已能独立复现超时。精确归因需在同一失败时刻对齐客户端与入口侧日志。
- 本轮为生产只读排查，未重启或改动服务。文档按 master 常规推送，仅做文档校验，无新的应用构建或 Release。

<a id="friendhosting-stage-check-20261122"></a>

### 00:42 起按请求区分公网入口与出口隧道

用户需要确定先修哪一段。客户端绑定物理网卡、固定第一阶段 IP、保留入口域名和证书校验。相同监控身份经 VLESS / WebSocket 请求 `www.gstatic.com/generate_204`，以 5 秒内取得目标 HTTP 204 为成功。三条路径在同一个约三分钟窗口各测 30 轮。

| 请求起点与经过的路径 | 日本 | 荷兰 | 罗马尼亚 |
| --- | ---: | ---: | ---: |
| 本机 → 公网入口 → WireGuard → 出口 → Google | 28/30 | 25/30 | 30/30 |
| 跳板本机 → 本机 Nginx → WireGuard → 出口 → Google | 30/30 | 30/30 | 30/30 |
| 跳板本机 → WireGuard 后端 → 出口 → Google | 30/30 | 30/30 | 30/30 |

- 7 次失败均在 192–201 毫秒内连上入口 TCP 443，但入口 TLS 握手到总限时仍未完成。按每个测试请求的标记对齐跳板 Nginx 日志和 WireGuard 接口，83 次成功均匹配后端 WebSocket 101，7 次失败均未出现后端请求。成功样本中，跳板发出 WebSocket 请求到收到后端 101 用时 116–178 毫秒。跳板直接经隧道访问目标的 90 次完整请求均在 2.22 秒内成功。
- 同窗口只测入口健康页，本机 27/30 成功、3 次停在 TLS；跳板本机回环 30/30 成功。另做 40 次独立入口握手，按每次 ClientHello 的随机值匹配公网网卡和客户端，37 次成功、3 次 TLS 超时。3 个超时的 ClientHello 都已到跳板，公网接口在 0.6–0.7 毫秒后均已发出首批握手数据。其中一次跳板多次重发同一序列范围，客户端到 4.994 秒才读到 1,428 字节；另两次仅凭首批包无法确定后续停顿的方向。这组采用本机系统 TLS 栈，与下述客户端内核单独计数。
- 使用已安装 Capybara 自带的 Mihomo 另建临时实例，保留订阅的 Chrome TLS 指纹、统一延迟选项和原测速接口，固定物理网卡与入口 IP。每条 15 次，日本、荷兰、罗马尼亚分别成功 14、14、15 次。43 条成功测速在跳板观测到后端 101。2 次测速失败中，1 条在跳板隧道未见对应请求，1 条已收到后端 101。日本这次测速约到 3.6 秒，跳板才向隧道发起 WebSocket 请求。后端 118 毫秒即回 101，随后几组数据往返各约 120 毫秒。最后一组 210 字节响应约到 5.17 秒才返回跳板，客户端 5.003 秒已报超时。跨机时间依据采样起点和两次时钟校对估算，误差约 0.1 秒；隧道内往返由跳板单机计时。
- 本轮可逐步计时的 7 次节点超时已经定位到本机到公网入口这一段。后续优先排查用户接入网络与入口之间的双向 TCP 443 传输。如需定位到具体运营商，可换接入网络，以同一入口复测并保留两端的失败时刻。样本不代表所有用户或其他时段。
- 生产操作仅含测量和只读观测，未改 Nginx、WireGuard、节点或超时配置。本轮文档本地校验后推送 master，无应用构建或新 Release。

<!-- desktop-login-diagnosis-20261118:start -->
## 2026-11-18：客户端网页登录打不开反馈

用户反馈：客户端发起用户登录后，网页登录界面打不开。核对 [浏览器授权决定](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)、[多入口恢复](./.agents/notes/implemented/architecture/2026-11-03-client-hub-recovery.md)及当前实现。

本机实测：macOS Capybara 0.1.16 点击账号登录，浏览器打开 capybarago.uk 的 /desktop/login；点击「登录官网并继续」后进入 /#/login 并出现邮箱、密码和登入按钮，无控制台错误。未填写真实账号或批准登录；测试授权已在客户端取消。不能将此记为完整账号登录验收。

HTTP 样本：Go/备用 app.capybarahub.fyi 的授权页、授权 JS、健康及公开配置接口均返回 200。第二轮 Go 授权页/JS/公开配置约 3.43/3.41/9.62 秒，备用约 5.11/4.37/3.68 秒；主 panel.js 1,425,744 字节，约 7.33 秒下载完成且与当前主题源码一致，两域授权 JS 也与源码一致。请求虽设置 --noproxy，但连接地址是 198.18.0.0/15 虚拟地址，说明仍经过本机代理网络；不能据此断言国内直连正常或确定用户故障为网络问题。

已确认的能力边界：客户端发起授权前只探测小型健康接口，授权开始后固定同一域名；「重新打开浏览器」重复原地址。它不验证浏览器网络/完整登录页面是否可达，因此 API 探测成功不保证浏览器能加载登录表单。尚无用户报错证据，不盲目更改授权协议或服务器配置。下一步需要用户系统、客户端版本、失败网址的域名与路径（不记录 request_id）、页面错误提示或截图，区分未唤起浏览器、连接超时、脚本加载失败及过期授权。未修改运行代码、未触发构建/部署/Release；仅记录本轮只读诊断，文档与笔记结构检查通过后提交 master。
<!-- desktop-login-diagnosis-20261118:end -->

# Xboard 项目进展记录

<!-- upload-only-20261107:start -->
## 2026-11-07：计费改为只上传

- 用户在只下载规则上线后明确改成“只计算上传，下载就不算”。现按客户端上传 × 原节点倍率扣量，下载免费；历史已用不回写。见[新决定](./.agents/notes/implemented/feature/2026-11-07-upload-only-billing.md)，旧下载决定保留历史队列语义与验收。
- 新增 upload_only 入队快照，TrafficBilling 同时识别 upload_only/download_only/缺标记双向。两个用户计费任务共用方向选择，StatServerJob 保留原始上下行。页面及审计同步当前口径。旧 download_only 任务不翻转含义，避免重试时按错误方向结算。
- 本地 PHP Operations/耗尽提醒 30 项/178 断言、前端 4 项、JS/PHP 语法及笔记校验通过。覆盖纯上传、纯下载、1×/2×/5×、历史三种模式及序列化重试。[计费 CI 42384074489](https://github.com/nanashiwang/Xboard/actions/runs/42384074489) 108 项/661 断言通过，邮件、注册、节点探测、网站、笔记工作流均通过。
- 代码提交 `1839948d38f9bffeac4b59db138c1c51bfc2dece` 已推送 master。[镜像 42384074420](https://github.com/nanashiwang/Xboard/actions/runs/42384074420) 完成 linux/amd64、linux/arm64，两平台 OCI revision 匹配。[部署 42384392887](https://github.com/nanashiwang/Xboard/actions/runs/42384392887) 已验证在线数据库备份，运行版本 1839948 且 Healthy。
- 上线前[快照 42384307722](https://github.com/nanashiwang/Xboard/actions/runs/42384307722)仍为只下载；上线后[快照一 42384539268](https://github.com/nanashiwang/Xboard/actions/runs/42384539268)、[快照二 42384684154](https://github.com/nanashiwang/Xboard/actions/runs/42384684154)七个运行源哈希匹配，新/旧/缺标记三种计费函数结果分别为 [111,0]/[0,222]/[111,222]。23:04:10→23:05:58 两笔新任务上传 60,279、下载 7,880、倍率 2；账户 u 增加 120,558、d 不变，日统计相同，精确吻合上传×倍率。公网内容寻址 panel.js 已回读确认仅上传说明。
- [代理验收 42384595332](https://github.com/nanashiwang/Xboard/actions/runs/42384595332)七条自有线路 HTTPS 出口/UDP DNS 通过；唯一失败仍是既有扩展 #392，整体工作流为失败，未将其写成全通过。复用八个节点已部署的 UDP 修复，本轮未升级节点。
- [正式网站 Release web-20261107-1839948](https://github.com/nanashiwang/Xboard/releases/tag/web-20261107-1839948)已发布：版本 20261107-1839948，镜像 ghcr.io/nanashiwang/xboard:1839948；三项附件为双架构 manifest、脱敏验证结果、SHA256SUMS，下载回读校验通过。没有新的客户端安装包。README/progress-log 在代码提交推送后已按完整 SHA 从 GitHub 回读，本次验收记录提交后再次回读。
- 客户端规则/全局仍未上报，DIRECT 不计费。历史用量未重算；回退旧镜像前须处理 upload_only 队列，旧版本不认识该模式。
<!-- upload-only-20261107:end -->

<!-- download-only-20261107:start -->
## 2026-11-07：只计下载与节点方向核查

- 用户要求上传免费、仅下载扣量，并询问是否四倍以及规则/全局、直连计费。原式为 `(上行+下行)×倍率`，不能按物理网卡收发次数推导四倍。反馈账号账面 u 占约 5%，但 UDP 方向误记使其不能代表全部真实上传或准确节省比例；原 2×/5× 倍率保留。
- UserService 为新任务快照 download_only；用户额度/日统计复用方向选择；原始任务与节点运维统计保留双向。旧任务继续旧规则，历史已用额度不回写。客户端模式仅存本地 routing.json，设备注册/流量接口不携带选择；真正客户端 DIRECT 不计费，规则命中代理仍计费。见[计费决定](./.agents/notes/implemented/feature/2026-11-07-download-only-billing.md)。
- 本地 PHP 28 项/170 断言、前端 10 项、语法及笔记结构通过；面板 CI [42361681811](https://github.com/nanashiwang/Xboard/actions/runs/42361681811) 106 项/653 断言通过，双架构镜像 [42361681559](https://github.com/nanashiwang/Xboard/actions/runs/42361681559) 完成，两个架构标签均核对为 0f3883f435585427b6ec2c3bed607bb90f6b610a。
- 固定上游 0a29338 的 UDP 快速路径：读回调方向倒置，写包装在提取计数器前被解包，导致漏计。原版 4 个快速路径组合失败；修复后普通/快速 × 上传/下载 × 有/无限速 8 组合及 singbox/tracker/service race 通过。[节点 CI 42363366636](https://github.com/nanashiwang/Xboard/actions/runs/42363366636) 成功，下载产物与本地哈希完全一致。见[节点决定](./.agents/notes/implemented/bug-fix/2026-11-07-node-udp-traffic-direction.md)。
- 美国02保存连接曾在第一跳认证失败；用户提供既有跳板后恢复，复用既有节点认证，未更改密码/权限。七个出口及入口扩展共八个进程已逐台备份并升级为 0a29338-metering.2，运行 SHA256 全部为 f002b9f882cc282911e6113c50d8f36a83cf77e2f558bd3104321a4cd104f6eb。香港原显示 v1.13，但二进制构建信息确认同一固定源码。原配置哈希、每个进程监听集合保持。备份在各机 /root/xboard-metering-backups/，保留旧程序、配置与 unit；未触发回退。
- [升级前基线 42364708127](https://github.com/nanashiwang/Xboard/actions/runs/42364708127)、[日本首台复测 42364937996](https://github.com/nanashiwang/Xboard/actions/runs/42364937996)、[全量节点复测 42365236546](https://github.com/nanashiwang/Xboard/actions/runs/42365236546)：七条自有线路 #322/#323/#324/#325/#354/#356/#358 HTTPS 真实出口与 UDP DNS 均通过；[面板切换后 42365934526](https://github.com/nanashiwang/Xboard/actions/runs/42365934526) 七条自有线路也全部通过。扩展 #392 四轮均连接失败，因此四个工作流整体结论为 failure。该故障早于本次升级，不写成新增回归，也不写成已修复；其余扩展线路和客户设备定量传输未验收。
- 面板[部署 42365436754](https://github.com/nanashiwang/Xboard/actions/runs/42365436754) 成功：数据库备份校验通过、容器 Healthy，应用版本 20261107-0f3883f。2026-11-07 18:49:05 与 18:52:36 只读快照核对，七个源文件哈希匹配；反馈账号 u 不变，d 增加 53,152 字节，恰等于两笔 download_only 任务下载 26,576 × 2；任务中另有上传 145,509 字节，未计入用户扣量。[流量对账 42365764875](https://github.com/nanashiwang/Xboard/actions/runs/42365764875) 成功。首轮近期队列读取曾报 RedisException，重试恢复；审计增加脱敏阶段标识并隔离设备读取失败，没有将该异常推断为扣费故障。
- 实现与运维提交依次为 0f3883f、335ffcf、545b2f4、16f1a49、34792c3，均推送 master。网站 [web-20261107-0f3883f](https://github.com/nanashiwang/Xboard/releases/tag/web-20261107-0f3883f) 提供双架构镜像说明、Linux amd64 节点程序、安装器、去标识化验证清单及 SHA256SUMS；无桌面客户端更新。正式 Release 已发布；五个附件重新下载并逐个核对 SHA256。临时凭据传递密钥及加密中间记录已删除，任务 SSH 会话关闭；已有服务器凭据和授权不变。README 与本文件按最终提交从 GitHub 回读核对。
<!-- download-only-20261107:end -->


<!-- traffic-audit-20261107:start -->
## 2026-11-07：流量扣量审计

- 用户反馈三天约用 10 GB，检查流量虚高；账号与凭据不写入仓库。审计工具 `6f73bc0` 已提交并推送 master。[生产审计 42356038298](https://github.com/nanashiwang/Xboard/actions/runs/42356038298)成功，运行 revision 为 `7277048`，六个计量源哈希匹配，未发现公开节点重复绑定机器；启用插件列表为支付与 Telegram 类，未据此推断挂载插件源码全部一致。
- 16:34 一致读取快照：该账号 11 月 5 日开通，额度 50 GiB，实际余额字段累计 39.27136 GiB；按日统计 11/5、11/6、11/7 分别约 3.80、17.00、18.49 GiB，几乎全部 2×。反推节点上报分别 1.90、8.50、9.24 GiB。上传已计入；没有该用户 5× 记录。日统计高于余额累计 7,755,708 字节（约 7.40 MiB，0.0184%），不把差额全部归因于单一故障，也不猜测回写历史。
- 有界近期日志发现 StatUserJob 锁错误 38 条、StatServerJob 14 条，失败队列没有流量/统计任务。统计用户逐条提交、节点日报先提交再写累计的旧逻辑在后半段失败后会重复前半段；四项故障注入在旧代码全部失败，修复后 Operations/耗尽提醒 21 项/115 断言通过。用户实际扣量由独立 TrafficFetchJob 处理，本轮不修改额度扣量、倍率或重置。
- [统计回滚决定](./.agents/notes/implemented/bug-fix/2026-11-07-traffic-stat-retry-atomicity.md)与[审计边界](./.agents/notes/implemented/process/2026-11-07-traffic-accounting-audit.md)。事务解决部分提交后重试；队列 ACK 丢失或节点重复上报仍缺端到端幂等证据，不宣称解决所有重复路径。
- 本地 PHP 语法、2× 夹具还原、邮箱脱敏、数据库哈希不变、笔记检查通过；GitHub 订单/运维/支付/节点 CI 99 项/598 断言、邮件 27 项/170 断言、节点专项 18 项/106 断言通过。现有日表无法追溯用户逐节点/逐请求原始字节；独立测试账号定量传输与真实客户端计数对账未执行。
- 用户补充要求“直接看看用户日志”，已增加运维提交 `80407b0`，并执行[用户近期任务审计](https://github.com/nanashiwang/Xboard/actions/runs/42356636439)：16:43 扫描 1113 个任务，匹配 66 条已完成扣量任务，15:43:53–16:42:53 主要为后端 #336 的 60 条 2× 上报（既有节点映射为美国02），其余五个节点只有少量字节。16:15–16:20 上报 515,342,502 字节（491.47 MiB），扣量 1,030,676,169 字节（982.93 MiB）；不能仅凭字节判定应用类型。16:43 日表差额为 7,823,228 字节，仍约 0.02%。
- 修复提交 `b48053d897232d432e8d3bed95b7abb8d38ec2d4` 已推送 master；[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/42356395077)成功并回读 manifest 确认 amd64/arm64。先前仅审计工具的镜像任务取消，避免旧镜像覆盖 latest。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/42357095667)通过一致性备份、版本检查与 Healthy；16:51 的[上线核验](https://github.com/nanashiwang/Xboard/actions/runs/42357244922)确认运行 revision 与六个计量源哈希匹配，失败队列无流量/统计任务。该账号累计 39.27249 GiB，历史统计差额仍为 7,823,228 字节；没有回写客户额度或历史统计。
- [网站 Release `web-20261107-b48053d`](https://github.com/nanashiwang/Xboard/releases/tag/web-20261107-b48053d)已发布，附件为去标识化运行核验、双架构 manifest 与 SHA256SUMS；本次无桌面安装包。README/progress 已按提交从 GitHub 回读；长期原始上报准确性与提交成功后 ACK 丢失仍不在本轮证明范围。
<!-- traffic-audit-20261107:end -->


<!-- browser-session-20261107:start -->
## 2026-11-07：网页登录保持时间

用户确认用户中心和管理后台都会很快退出，希望延长保持时间。代码核对发现用户主题 PN 保存 21600 秒、管理发行包保存 259200 秒，而 AuthService 签发一年 Sanctum 令牌；线上 Go 主包 SHA256 de0b60e4fe37f48e37c4c159e8cdf490fb4fb591053d6bedfbe3c923f9106465 确认旧 6 小时与任意账号查询失败即清除的逻辑。

两端新登录统一 2592000 秒（30 天），固定计时，旧登录重新登录生效。用户中心仅明确认证拒绝清除凭据，临时错误取消导航并保留登录。管理前端沿用固定上游子模块，镜像构建时精确补丁并生成新哈希入口，匹配失败中止；不改子模块引用。取舍、边界与旧笔记审计见[决定](./.agents/notes/implemented/bug-fix/2026-11-07-browser-login-retention.md)。

- 本地：真实打包存储函数模拟第 29/30 天、主动退出、网络/429/502/非认证403、认证401/403、导航、补丁幂等与不匹配拒绝，合计前端 28 项通过。
- PHP 相关回归 23 项/211 断言、PHP/JS 语法、Blade 编译通过；Actionlint 排除远程 shell 既有 SC2016 信息提示后通过；工作流笔记校验提交前执行。
- 发布复用现有 amd64/arm64 镜像和日期-SHA 版本，使用 web 前缀 GitHub Release 记录网站更新；无桌面安装包变更。代码 `7277048` 已中文提交并推送 `master`；README/progress-log 已按精确 SHA 从 GitHub 回读一致。
- [网站 CI](https://github.com/nanashiwang/Xboard/actions/runs/42277831215)成功：新增登录 13 项、授权脚本 14 项、网站/邀请/恢复前端 18 项、完整桌面 PHP 86 项/959 断言；运维与注册安全、笔记工作流通过。[Docker 构建](https://github.com/nanashiwang/Xboard/actions/runs/42277831015)成功，registry manifest 实读含 linux/amd64 与 linux/arm64。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/42279405895)成功：在线数据库备份验证通过，容器 Healthy，运行 revision 与代码 SHA 一致。[只读核验](https://github.com/nanashiwang/Xboard/actions/runs/42279875751)确认版本 `20261107-7277048`、两端 30 天、用户网络失败保留、管理入口内容哈希、无短全局到期全部通过；挂载不覆盖上述代码。Go 两个公开脚本均 HTTP 200 且内容 SHA256 与本次产物匹配；用户包 `a94dcb8c…483bc2751`，管理包 `a8fd06e1…385a5d07`。
- [Release web-20261107-7277048](https://github.com/nanashiwang/Xboard/releases/tag/web-20261107-7277048) 已公开，包含运行核验 JSON、双架构 manifest 和资源摘要三个附件；无桌面版本变化。GitHub 状态读取曾遇 TLS 超时，重试后以实际 workflow 成功及线上内容核验收口，未将查询失败当作部署失败。
- 真实浏览器重新登录和实际等待 30 天尚未验收；时间推进测试验证到期规则。不同域名、清除浏览器数据、主动退出或服务端撤销仍会要求登录。
<!-- browser-session-20261107:end -->

<!-- dedicated-probe-recovery-20261105:start -->
## 2026-11-05：恢复独享出口与 NAS 探针面板连接

用户提供 216.36.108.173 的服务器访问方式，并明确选择“恢复 Xboard 独享套餐出口”。本轮按[恢复决定](./.agents/notes/implemented/bug-fix/2026-11-05-dedicated-probe-panel-origin.md)复用现有固定池；不新开 SOCKS5 服务、不重建套餐或节点，不调整每出口五账号、2× 计量及原健康门槛。

- 出口现场：xboard-node active/running、31443 监听、WireGuard 最新握手和 10.79.0.1 路由正常，未修改或重启出口服务。NAS 探针容器仍运行 1.1.0，但日志持续 URLError/RemoteDisconnected；agent.json 仍指向 taige.us。
- 从 NAS 容器使用原令牌做严格 HTTPS 对照：旧域两次尝试 44.77 秒后超时；Go 1.14 秒、备用应用域 1.92 秒认证成功，均返回原七个节点与入口 #1，无账号/节点错误。运行 probe.py 与仓库摘要一致，排除凭空换版本；选择现行主面板 Go。
- 01:19:20 仅重建 xboard-node-probe 容器。先在 `/home/nanashiwang/xboard-node-probe/backups/20261105-panel-origin-1793812749` 保存 0600 的 agent.before.json、传输间隔快照与操作摘要，再原子修改 panel_url。回读确认 token 和其他字段不变，宿主/容器配置摘要一致，state 预算键和时间保留、原镜像 ID 与 Compose 摘要不变、其他容器 ID 不变。备份含凭据，只保存在 NAS；回退步骤见决定与[探针运维](./docs/zh-CN/installation/node-probes.md)。
- #322 在北京时间 01:19:28、01:20:58、01:22:08 三轮自然检测中，Cloudflare 200、Google 204、实际出口 216.36.108.173 均通过；首轮上传和下载各 262144 字节完整成功。切换后的面板/上报错误均 0，没有修改 healthy 或 checked_at。
- [生产容量验收 41876873624](https://github.com/nanashiwang/Xboard/actions/runs/41876873624)成功，工作流提交 `5c343b72df26fa87300329fb8c56d7ec9e264ff2`，01:22:03 实测出口 #14 healthy=true、checked_at=第二轮真实样本；总容量 5、健康可售 5、订阅/占用/预留均 0。公开套餐接口返回 #1–#5，独享商品已恢复显示。
- 七条原任务持续运行，该轮普通美国、香港、日本、罗马尼亚也有成功；荷兰 #356 仍检测失败，未标成健康，不属于本次独享恢复。没有创建订单、客户分配或支付，未做新购后的真人客户端验收，也不把短时成功称为长期稳定。

运行配置已实施；未修改应用或探针代码，版本保持原值，未触发新镜像构建、应用部署或 GitHub Release。README、能力地图、原探针决定、运维及本次 implemented 笔记同步；提交前执行文档回读、链接、差异与工作区/独立提交快照的 `python3 .agents/workflow.py verify`。中文文档提交 `[skip ci]` 推送 `master`，按精确 SHA 回读 README/progress-log，原有未提交内容保留；最终提交和回读状态由交付回复报告。
<!-- dedicated-probe-recovery-20261105:end -->

<!-- dedicated-plan-audit-20261105:start -->
## 2026-11-05：独享套餐购买列表隐藏诊断

用户询问购买套餐中为何没有独享套餐。核对能力地图的家宽容量、固定池与订单分配入口；复用[原固定池决定](./.agents/notes/implemented/feature/2026-10-19-owned-fixed-exit-pool.md)及[容量看板决定](./.agents/notes/implemented/feature/2026-10-30-residential-capacity-dashboard.md)，本轮没有修改设计或配置。

- [生产只读容量检查 41872500519](https://github.com/nanashiwang/Xboard/actions/runs/41872500519)成功，工作流提交 `5bee8d16352a01cf1a8e1996ea303e26af9deb48`，数据时间为北京时间 00:56:34；管理员鉴权检查与已部署容量资产一致性检查通过。
- 套餐 #5“美国独享家宽IP”仍 selling=true；总容量及套餐上限均 5，订阅、占用、预留均 0；healthy_free_slots=0、available_slots=0。唯一启用的主用出口 #14 为 216.36.108.173，healthy=false、checked_at=null，空位 5 但可分配名额 0。
- 当前公开 GET `/api/v1/guest/plan/fetch` 返回 HTTP 200，仅含 #1 轻量版、#2 标准版、#3 进阶版、#4 旗舰版，未返回 #5；访客及登录用户列表都调用 [PlanService::getAvailablePlans](./app/Services/PlanService.php)，要求 show/sell 开启并且 hasCapacity=true。独享容量检查委托 [DedicatedExitService](./app/Services/DedicatedExitService.php)，只接受启用、非备用、健康且检测结果在 300 秒内的有空位出口；本轮健康名额为 0 足以触发隐藏。
- 补取此前排队的[只读检查 41861958679](https://github.com/nanashiwang/Xboard/actions/runs/41861958679)，其后续实际已成功：套餐 show=true、sell=1、renew=true，固定出口状态与本轮一致。自建探针 #1 最后联系为 11 月 4 日 19:22:10，固定源 #322 最新完整路径样本为 11 月 2 日 00:04:43；当时 healthy 的样本已远超 300 秒有效期，不能继续当成健康证明。这补充了前次仅观察到排队、取消请求未成功的终态。
- [DedicatedExitHealthService](./app/Services/DedicatedExitHealthService.php)在完整链路证据过期、缺失或配置不匹配时置 healthy=false 并清空 checked_at；后端心跳正常不能替代完整代理检测。过期样本足以解释当前保护条件不满足；本轮未登录 NAS 排查为何停止有效上报，也未做真实代理请求，因此不能把该状态直接认定为服务器宕机。

结论：购买列表按健康容量规则自动隐藏独享套餐。后续应恢复完整链路探针上报并实测独享出口，满足现有连续成功与有效期要求后再验购买列表、下单及分配；不伪造健康、不绕过容量保护。本轮无配置、代码或用户权益变更。

仅记录诊断结论；文档回读、新增链接、差异及工作区/独立提交快照的 `python3 .agents/workflow.py verify` 通过后，中文 `[skip ci]` 提交推送 `master` 并按 SHA 回读 GitHub README/progress-log。保留既有未提交改动；未运行业务测试或构建，不修改版本、不部署、不创建 Release，提交及回读终态由交付回复报告。
<!-- dedicated-plan-audit-20261105:end -->

<!-- qiyun-socks-audit-20261105:start -->
## 2026-11-05：七云旧出口 SOCKS5 能力核查

用户提供服务器登录信息，询问 `192.204.56.29` 是否已有类似其他机器的带账号密码 SOCKS5 URL。核对能力地图与[美国出口退役决定](./.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)：该 IP 是原七云 CF 美国备用；Xboard 节点配置本身不能证明存在独立 SOCKS5 入口。本次仅查现状，未实施新的代理服务，也未保存或复述认证信息。

- 通过本机 known_hosts 中已有主机公钥校验，以用户提供的 SSH 身份完成只读登录；服务器返回 UTC 2026-11-04 16:13:51，即北京时间 11 月 5 日 00:13:51。
- `ss -lntup` 显示公网 TCP 22/80/443、本地 DNS 53 与 WireGuard UDP 51820，没有 1080 监听。相关服务筛查仅见 Nginx 和 xboard-node 正在运行；未发现常见 SOCKS/Dante/3proxy/sing-box/gost 配置目录，Docker 命令不存在。
- nftables 规则中未发现 1080 或 DNAT/redirect 转发；服务器自身连接 127.0.0.1:1080 返回 ECONNREFUSED。本机外部 TCP 建连出现成功，但发送仅含协议/认证方式的 SOCKS5 问候后超时，未获协议响应；不能把 TCP 建连当作代理可用证明，也未使用示例代理账号测试。
- 结论：未发现当前可直接使用的 SOCKS5 地址；22 是 SSH 端口，SSH 凭据不能直接作为代理凭据。服务器可另行配置 SOCKS5 专用服务，但仅替换其他 URL 的 IP 不可用。此结论不等同于对该机器所有非标准配置的完整取证。

检查完成后关闭 SSH 会话；未安装软件、启停服务、修改防火墙或生产节点。仅同步本记录与 README，复用原架构边界；提交前执行文档回读、新增链接、差异与工作区/独立提交快照的 `python3 .agents/workflow.py verify`。保留已有未提交改动，以中文 `[skip ci]` 提交推送 `master` 并按 SHA 回读 GitHub 两文件；提交和回读终态由交付回复报告。无业务代码或版本变更，不触发构建、部署或 Release。
<!-- qiyun-socks-audit-20261105:end -->

<!-- us-inventory-audit-20261104:start -->
## 2026-11-04：当前美国家宽保留清单

用户询问目前仍在使用的美国家宽节点。核对能力地图的“自建美国出口按套餐分离”、[原退役决定](./.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)与同会话已成功完成的[生产只读检查 41860779617](https://github.com/nanashiwang/Xboard/actions/runs/41860779617)，以北京时间 23:44:14 的全量节点、固定池及绑定快照为证据。

| 节点 | 实际出口 IP | 当前用途 | 公开源／后端／机器 |
| --- | --- | --- | --- |
| 美国01｜2×｜家宽 | 216.36.108.128 | 普通组 1–4 共享，监控组 6 | #324／#337／#14 |
| 美国02｜2×｜家宽 | 192.220.24.147 | 普通组 1–4 共享，监控组 6 | #323／#336／#13 |
| 美国10｜2×｜家宽 | 216.36.108.173 | 独享组 5 固定出口池，源记录仅监控组 6；客户别名 #348 | #322／#335／#12 |

三个后端均 enabled=true，最近心跳分别为 23:43:42、23:43:53、23:43:49。美国10是唯一启用的固定出口 #14，enabled=true、standby=false、healthy=false、checked_at=null，分配表当前为空；依据现有健康规则不能视为健康可分配容量。此为当前快照，10 月 28 日“占用1/5且健康”的验收值只代表当时。

探针 #1 仍覆盖三个源节点，但最近完整链路样本停留于 11 月 2 日：#322/#323 当时 healthy，#324 当时 degraded；旧样本不能判定当前实际连通性，后端心跳也不代表用户代理成功。本轮未使用客户身份测速或触发分配；“家宽”沿用项目既有运营标记，未新增 IP 属性认证。已退役美国出口不计入这三台。

追加的[重复刷新 41861958679](https://github.com/nanashiwang/Xboard/actions/runs/41861958679)仍排队未取得新结果；普通及强制取消请求均返回 HTTP 409（任务非运行中），未确认取消，不作为核查依据。本轮仅记录清单及健康/占用边界，未改生产或原架构决定；文档回读、新增链接、差异与工作区/独立提交快照的 `python3 .agents/workflow.py verify` 通过后，以中文 `[skip ci]` 提交推送 `master`，并按 SHA 回读 GitHub README/progress-log。既有未提交内容保持；不改版本，不触发业务构建、部署或 Release，提交与回读终态由交付回复报告。
<!-- us-inventory-audit-20261104:end -->

<!-- hk-ip-audit-20261104:start -->
## 2026-11-04：103.24.217.171 香港出口使用核查

用户继续询问该 IP 是否使用中。核对能力地图、[第一阶段迁移运维](./docs/zh-CN/installation/vpn-stage1.md)及[美国退役决定](./.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)：原香港机器迁出主入口职责后仍保留香港出口；10 月 28 日美国出口收敛未撤下香港公共备用。

- [只读检查 41860779617](https://github.com/nanashiwang/Xboard/actions/runs/41860779617)成功，操作为 `inspect-dedicated`，工作流提交 `7edccb68b16c7d8463adbcf51082d4910a899325`；生产数据读取时间为北京时间 23:44:14。
- 机器 #3、后端 #338 的 host 为该 IP，`enabled=true`、`show=false`、权限组 1–6；公开节点 #325“香港01｜1×”关联 #338，`show=true`、权限组 1–6，最近后端心跳为 23:43:47。
- 公开节点的 `enabled=false` 是此项目的父子节点设计：机器只加载 enabled 后端，订阅依据 show 与权限组筛选公开记录，不能据此认定 #325 停用。源码入口见 [ServerService](./app/Services/ServerService.php)。
- 探针 #1 仍监测 #325，但最新完整链路样本为 11 月 2 日 00:04:46，状态 degraded、无成功出口 IP；该旧样本不能证明当前故障或当前可用。本次未执行真实用户代理测试，也未统计当前在线连接。
- 结论：该机器仍被 Xboard 配置为普通套餐香港出口及独享套餐香港备用，不能按闲置服务器停机/退租；当前主入口为另一台机器。若要清退，需先迁移香港出口并验证订阅、权限和实际连接。

仅更新核查文档，复用现有架构决定；未修改生产配置、监控、节点或服务。提交前执行文档回读、新增链接与差异检查、工作区和独立提交快照的 `python3 .agents/workflow.py verify`；原有未提交改动保持。文档以中文 `[skip ci]` 提交推送 `master`，随后从 GitHub 按精确 SHA 回读 README/progress-log，终态由交付回复报告；不改版本，不触发业务构建、部署或 Release。
<!-- hk-ip-audit-20261104:end -->

<!-- retired-ip-audit-20261104:start -->
## 2026-11-04：154.44.1.123 节点用途核查

用户询问该服务器是否仍用于本项目。核对能力地图及[美国出口退役决定](./.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)：历史提交 `e40909d` 将该 IP 以源节点 #326 接入固定池，`f6bc019` 于 10 月 28 日从当前出口清单移除；本轮未修改原方案或业务配置。

- [Production Deploy 只读检查 41848580226](https://github.com/nanashiwang/Xboard/actions/runs/41848580226)成功，操作为 `inspect-dedicated`，工作流提交 `390809bcc37c7d2eb82d988b01170b379bfeaafa`；生产数据读取时间为北京时间 22:32:43。
- 在全部 135 条节点记录中，该 IP 对应机器 #15 的后端 #339；源节点 #326 和独享别名 #351 均指向该后端，三条记录 `enabled=false`、`show=false`、`group_ids=[]`。
- 固定出口 #17 对应该 IP，`enabled=false`、`standby=false`，没有分配绑定；两个启用探针的节点列表及预期出口均不再引用它。残留 `healthy=true` 的检查时间为 10 月 28 日 15:32:02，不能作为当前在线或使用证据。
- 结论：当前 Xboard 套餐分发、固定出口分配和启用的完整路径探针不依赖此机器。原退役记录说明旧隧道/路径保留作回退，本轮没有登录该机器核查其他服务，也没有操作服务商续费或销毁。

本轮仅记录诊断结果，复用原决定及能力边界。提交前执行文档回读、链接检查、差异检查及工作区/独立提交快照的 `python3 .agents/workflow.py verify`；既有未提交内容保留。中文文档提交使用 `[skip ci]` 推送 `master`，随后按提交 SHA 从 GitHub 回读 README/progress-log；具体提交和回读终态由本次交付报告。不改应用或客户端版本，不触发业务构建、部署或 GitHub Release。
<!-- retired-ip-audit-20261104:end -->

<!-- hub-recovery-20261103:start -->
## 2026-11-03：客户端 Go／Hub 自动兜底

用户确认第三方客户端自行回网站重新订阅，随后明确授权修改代码、提交推送、发布新版及部署。按[决定](./.agents/notes/implemented/architecture/2026-11-03-client-hub-recovery.md)实现0.1.14：Go主服务 + Hub应用子域、只读探测/GET切换、写操作不重放、浏览器单次授权固定入口、网络错误不误清登录；签名入口清单支持未来换域；更新检查与包下载均有独立Hub路径，沿用原签名公钥及应用身份。

- 本地：前端75、脚本17、Rust66通过/1项钥匙串手工忽略；PHP桌面86项956断言/1项缺少外部sing-box跳过；Hub7、分发7、域名5及工作流结构检查通过。原生首次检查发现新增直连规则导致旧索引断言需同步，修正后完整通过；PHP通过既有Docker镜像执行，宿主未安装PHP。
- DNS：Cloudflare已回读`app.capybarahub.fyi`的代理A记录指向既有源站，Hub根CNAME保持。源站只读inspect工作流41635447007成功，派生源vhost SHA与受控脚本一致。
- 提交/应用部署：`434f85544f740ea60a262a2d0a2b2004c985f9c7`已推送master，README/progress按精确SHA远端回读一致；镜像41637290844、网站检查41637290686成功，生产41638550441回读相同SHA且Healthy。备用域prepare41637364540成功；activate41637596222首次reload后立即TLS检查失败，后续未放宽TLS，verify41639127281严格验证根页、下载页、浏览器授权页、配置及健康接口全部成功，证书续期timer active。Cloudflare严格模式和Turnstile新增Hub域已回读。四平台发行41637354723仍在进行。
- 手动重新订阅：发现原网站全局subscribe_url仍会返回Go，补充仅固定备用Host使用配置内HTTPS地址；三种导入和用户订阅API回归通过，任意Host无法改写目的域，主设置不变。客户端下载指南同步说明此路径，第三方软件不新增自动切换。
- [发行41637354723](https://github.com/nanashiwang/Xboard/actions/runs/41637354723)四目标构建、原公钥包验签和publish均成功；[0.1.14](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.14)非草稿、目标434f855、21附件回读齐全。四份JSON下载摘要与Release一致；下载清单已按Release摘要生成，恢复JSON构建校验通过。后续官网静态同步、Hub上传和完整下载验签分别记录，不以发行成功代替全部生产验收。
- 分发提交`1b963ad`已推送master且README/progress远端回读一致，网站CI41642039515通过，镜像41642039403成功，静态同步41642188846成功。Hub第一次上传e15c49b5成功，线上两个恢复JSON与Release逐字节一致且no-store；安装包Range返回502，发现Worker把Cloudflare第三参数ExecutionContext当作测试fetcher，新增真实入口调用回归并修复包装入口，5项下载Worker测试通过。此处记录失败及修复，不将首次页面部署当作下载验收。
- 修复`0954c30`已推送且README/progress回读一致，网站CI41642956541、笔记41642956594成功。Hub最终部署`aa23be23-fd13-47fc-a0ca-d949174d64da`成功，Windows Range为206且Content-Range正确；完整28,620,115字节Windows包摘要与原公钥签名通过。Go/备用应用域/Hub的线上更新JSON与Release一致；浏览器确认Hub的0.1.14五种安装包和备用官网入口，备用登录页可打开。
- 生产41642790468成功，运行SHA`1b963ad4cb18bec6b5c179ef1cde4c1467ab82a4`、镜像`sha256:8981878ed0bfd73ca310d855e73b27874990e7c224e3089184221ac18bf7617e`、Healthy；指南同步41642311151备份后更新第5篇，其他文章保持。21附件元数据与总校验表一致，本机ARM更新包及签名入口验签通过；本机大包下载较慢，增加只读全量分发CI继续验证全部Hub包。真实用户授权/订阅与各平台安装、国内三网直连尚未验收。
- 最终全量验收：[41644576388](https://github.com/nanashiwang/Xboard/actions/runs/41644576388)成功，21个Release附件、Hub的7个完整安装/更新包及2个恢复JSON逐个大小和SHA-256均通过；Release/Hub两条路径的4目标更新包与签名入口信封均通过原发行公钥验证。发布源434f855、官网与后端1b963ad、Worker修复0954c30、验收/运维记录d839bd4均已中文提交推送master，README/progress均按提交SHA远端回读一致。新增验收工作流的YAML、Python、Node语法和actionlint均通过；最终文档另行提交，未修改运行代码或生成空版本。
- 交付边界：自动切换从0.1.14起生效；已失联旧版需通过Hub覆盖安装。手机/第三方仍按用户决定重新登录备用官网导入；只修正网站返回的订阅域名。共用后台和数据库，不构成服务器灾备；真实账号授权/订阅操作、各平台实际安装及国内三网验证仍未执行。未改为每次push自动生产部署，沿用现有发布/部署流程完成本次上线。
- 保留既有香港入口、Windows代理兼容及README/能力地图/进展的无关未提交改动；不会混入本次提交。
<!-- hub-recovery-20261103:end -->

<!-- ticket-created-admin-email-20261103:start -->
## 2026-11-03：新工单通知管理员邮箱

用户要求客户发起工单时管理员邮箱也收到通知。按[通知决定](./.agents/notes/implemented/feature/2026-11-03-ticket-created-admin-email.md)复用 TicketService、SendEmailJob、send_email、MailService 和 notify 模板，在事务提交后通知所有未封禁且邮箱有效的 is_admin 账号；不包含仅 is_staff 的账号。邮箱规范化去重、分别投递，正文包含编号、客户邮箱、主题和首次消息，按纯文本转义。普通新工单与提现工单共用创建服务；没有补发历史工单或给客户发送创建确认。

每张新工单独立通知，不套用管理员回复客户的 30 分钟限制；客户后续回复与 Telegram 规则保持原行为。入队异常仅记录工单/管理员 ID 与异常类型，不使已提交工单返回失败，并继续处理其他管理员。旧创建流程的重复工单和消息失败分支曾先回滚再由 catch 回滚，现移除重复回滚，避免撤销外层事务。

本地禁网 PHP 8.2.33、SQLite 内存库及 ArrayTransport/队列替身验证：新增工单专项 9 项，完整邮件回归 27 项 / 170 断言通过；覆盖实际用户创建/回复 API、管理员收件范围、邮箱去重、默认/定制模板转义、事务提交/回滚、重复请求拒绝与连续新工单、队列故障隔离、无有效收件人、原管理员回复邮件限频。修改 PHP 文件语法通过；提交前执行 workflow verify、链接和隔离差异检查。

源码 `c627c671462129c191e1c7f827bb9910c2806218` 已中文提交推送 master，README/progress 按精确 SHA 从 GitHub 回读一致。[邮件 CI](https://github.com/nanashiwang/Xboard/actions/runs/41589181643)再次通过 27 项 / 170 断言，[笔记](https://github.com/nanashiwang/Xboard/actions/runs/41589181625)、[节点检查](https://github.com/nanashiwang/Xboard/actions/runs/41589181650)和[双架构构建](https://github.com/nanashiwang/Xboard/actions/runs/41589181633)均成功；GHCR `c627c67` manifest 回读确认 linux/amd64 与 linux/arm64。

[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/41589706488)于北京时间 14:26 完成：SQLite 备份 before-deploy-02gzoqvs.sqlite 已验证，Nothing to migrate，容器 Healthy，运行 revision 完整匹配 c627c67，镜像 sha256:176046a5bb1bb2b2cd0c180633f183e253f04460e74f7a79ebe0a1e18850754d。随后 capybarago.uk 官网返回 200，页面标记 20261103-c627c67。查询 GitHub 时两次 TLS 超时重试恢复，不属于构建或部署失败。本次没有创建生产测试工单或发送测试邮件，管理员实际收件箱送达仍待真实工单验证。

仅网站后端改动，无数据库迁移、桌面版本或独立 GitHub Release；镜像/页面构建标识为 20261103-c627c67，不将其与 config/app.php 的固定版本混同。本交付记录单独以中文文档提交推送 master，并回读 README/progress；其他香港入口、Windows 代理和共享文档改动保留。通知提交后入队之间没有持久 outbox，故障可能需要人工处理，SMTP 接受不等于收件箱送达。
<!-- ticket-created-admin-email-20261103:end -->

<!-- ticket-mail-audit-20261103:start -->
## 2026-11-03：工单邮箱通知能力核对

用户询问管理员回复客户、客户发起工单时是否有邮箱通知。本次沿能力地图检查用户/管理员控制器、TicketService、邮件任务与 Telegram 插件，仅记录现有行为，没有修改通知逻辑或发送测试消息。

- [TicketService](./app/Services/TicketService.php) 的 replyByAdmin 保存回复后调用 sendEmailNotify，向工单所属客户注册邮箱发送 notify 模板，正文含工单主题和本条回复。按客户 ID 缓存 1800 秒，窗口内后续回复不再次入队；缓存先于发送写入，发送失败也不会立即解除这段抑制。
- [用户工单控制器](./app/Http/Controllers/V1/User/TicketController.php) 新建与回复仅触发对应插件钩子，没有内置管理员邮件或新建工单确认邮件。[Telegram 插件](./plugins/Telegram/Plugin.php) 监听两种事件，需插件启用、工单通知开启、机器人及管理员接收配置有效；本次未检查线上启用状态。
- [SendEmailJob](./app/Jobs/SendEmailJob.php) 默认投递 send_email 队列，最多三次尝试，依赖既有 [MailService](./app/Services/MailService.php) 和 SMTP。源码具备发信逻辑不代表某封邮件已经送达；本次未检查生产工单日志、队列或收件箱。

本轮只更新 README、能力地图和本记录，没有架构或行为取舍，免建决策笔记。后续若要求客户新建/回复时邮件提醒管理员，需补充收件配置与触发逻辑；本次没有实施该功能。提交前执行 workflow verify、文档链接和任务差异检查；本次文档提交的中文 commit、master 推送及 GitHub 按 SHA 回读结果在交付回复记录。未运行业务测试/构建、未部署，未变更版本号或发布 Release；保留已有未提交改动。
<!-- ticket-mail-audit-20261103:end -->

<!-- subscription-network-20261103:start -->
## 2026-11-03：订阅导入与流量同步网络诊断

用户反馈：电脑导入成功但同步流量提示“未知网络错误”；手机导入直接提示“net/http: TLS handshake timeout”。已询问两端客户端、订阅域名（不收集完整 token URL）及手机 Wi-Fi/移动网络；截至本次记录尚未答复。排查沿用[Go 入口决定](./.agents/notes/implemented/architecture/2026-11-02-go-direct-relay.md)，仅补事实，没有重新设计入口。

- 源码：routes/web.php 的 /s/{token} 与旧 /api/v1/client/subscribe 均经 client 鉴权进入 ClientController；Clash/ClashMeta/SingBox 等协议将 upload/download/total/expire 作为 subscription-userinfo 响应头返回。没有证据表明用户所用客户端采用何种流量刷新实现。Go 官方 net/http 的同名错误来自握手计时器，在取得订阅 HTTP 响应前发生，见[官方源码](https://go.dev/src/net/http/transport.go)。
- 北京时间 13:58 起，同局域网 Windows 确认 ProxyEnable=0、无 PAC/代理环境变量/所查代理内核进程，IPv4 默认出口为 WLAN。所有请求显式 --noproxy，保留证书校验；未更改用户网络。Go A 为 155.103.118.155；新域公开配置接口首轮 200/1.391 秒，随后五次独立请求全 200/0.675–1.004 秒，累计 6/6。百度同期 200/0.250 秒。
- 旧域 taige.us：Windows 默认 A 返回 8.7.198.46，而 Google HTTPS DNS 查询为 CF 104.21.13.31/172.67.132.124；默认请求 curl35 重置。固定正确 CF 104.21.13.31 保留 Host/SNI 后，TCP 0.210 秒建立、TLS 未完成即重置（总计 0.229 秒），因此不能只靠改 DNS 宣称恢复。新域 HTTPS DNS 与 Windows 一致且无 AAAA。
- board.taige.us：首次公开配置经 IPv6 返回 200/1.382 秒；固定与旧域相同 CF IPv4 后 TLS 0.440 秒完成，但 HTTP 请求阶段重置（curl56/0.630 秒）。保留失败样本，不能将其说成稳定可用的替代入口。
- 跳板：Nginx active；当前 capybarago.uk 证书有效期 2026-11-02 至 2027-01-31，Let's Encrypt YE1。SSH 内部严格 TLS 检查：回环入口公开配置 200/0.114 秒，直接源站 200/0.207 秒，证书验证均为 0。只证明服务端和本轮路径可用，不代表手机所处运营商链路已恢复。

结论与后续：已确认旧域在该无代理 Windows 网络仍失败，新域与服务端本轮成功；手机 TLS 超时属于连接阶段，但未知实际域名，不能把旧域问题直接认定为用户本次根因。电脑导入成功也不能证明后续独立刷新连接成功。若仍保存旧域，从新官网复制原账号订阅重新导入；若已用新域，下一步是 Wi-Fi/移动网络对照和客户端实际请求日志。未读取客户凭据、未验证真实订阅内容或流量头、未更改 DNS/证书/模板/节点/客户端，尚未声称已修复。

本次仅同步 README、能力地图、现有入口笔记及本记录；执行笔记结构、链接、差异和隔离暂存检查后中文提交推送 master，并按精确提交从 GitHub 回读 README/progress。无业务代码构建、生产部署或新版 Release；保留其他香港入口、Windows 代理与共享文档改动。实际提交/推送/回读结果在交付回复报告。
<!-- subscription-network-20261103:end -->

<!-- taige-simple-home-20261103:start -->
## 2026-11-03：taige首页只保留账号登录注册

用户要求旧taige首页也简化，只保留账号登录注册。使用明确的account_entry_hosts匹配taige.us，复用既有轻量入口Blade与哈希面板，白底中央两按钮；原风景首页不在此域渲染。Go单按钮、board首页、API/订阅/下载/授权/回调不重定向。未改账号、注册策略、DNS或代理设置。

本地PHP首页/静态资源/下载24项235断言，网页启动与邀请13项，45篇笔记结构/链接校验通过。沿用[原首页决定](./.agents/notes/implemented/feature/2026-10-23-capybara-website-home.md)与[双域分工](./.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md)。生产镜像构建和部署另验；仅网站改动，不发布无关客户端版本。保留已有香港入口、Windows代理及共享文档的其他脏改动。

源码84e52a0bbc1d21d509854c01595c90c82a3cd3ca已推送master，README/progress从GitHub按SHA回读一致；网站41573228167、笔记41573228264、双架构镜像41573228215以及Node Probe/Mail检查均成功。生产部署41573641521成功，容器Healthy，运行revision完整匹配84e52a0，镜像sha256:6306162c577f6e6f236f7ff94ef8ab221403d9504ed988077fee714d243c8de2。

实际Chrome刷新taige根页仅见“账号登录”“注册账号”；登录按钮进入原登录表单，浏览器返回恢复简洁首页，注册按钮进入原注册表单。已保存线上截图；未提交密码、注册或支付，不把表单入口验收写成身份/资金业务验收。网站没有独立GitHub Release安装包流程，沿用镜像部署，本轮不改变0.1.13客户端。
<!-- taige-simple-home-20261103:end -->

<!-- capybara-invitation-20261103:start -->
## 2026-11-03：邀请改为导航入口与旧站兼容

用户希望分享地址方便收藏，同时旧taige可在有代理时继续访问更新。确认用户贴出的/s是节点订阅，保持其响应协议；按文字请求将邀请好友的复制链接与二维码改为Hub，不挪动订阅token。桌面0.1.13与官网主题统一分享导航链接，Hub显式点击后传邀请码至Go/旧taige注册页，下载返回保留邀请码；无效参数、32位订阅式token、外部目标忽略。旧直达注册链接继续有效。

- 旧taige经本机既有HTTP代理：兼容索引200/1.85秒、0.1.12四目标且包域仍taige；Windows包Range206/4096字节、严格TLS通过。不是旧客户端内升级实测；旧更新HTTP no_proxy，TUN也须确保该域没有DIRECT绕过代理。
- 新增三项导航/邀请码/主题契约测试，与既有网页前端共24项通过；桌面75前端、17脚本及Vite构建通过；Hub静态构建通过。本轮不改账号、订阅token或系统代理。
- 原生版本按现有四目标工作流发布；当前尚未完成GitHub Release、Hub与应用生产部署，不把本地结果当上线。使用[既有邀请笔记](./.agents/notes/implemented/feature/2026-10-26-capybara-invitations.md)，保留香港入口及Windows代理的其他未提交改动。

0.1.13源码11b7846已推送master；原生工作流41567834180四目标及发布全部成功，19附件正式Release公开，11包文件摘要和四目标签名在发布流程校验。Rust60通过/1手工测试忽略。浏览器本地Hub下载往返保留邀请码，进入真实Go注册页后邀请码Ab123456已填入（未提交注册）。官网主题无源码的精确替换加入CI契约检查，下载/教程清单已准备同步。README与progress已按源码SHA从GitHub回读。

### 最终上线与验收

- 用户随后明确确认“是，修改邀请好友链接，订阅保持可用”，与本次实施范围一致；订阅协议、凭据与节点身份未变。
- 分发提交7bca7ce已推送master，下载PHP15项151断言、分发/教程11项、actionlint、笔记检查通过；新增邀请契约已加入Website Home CI。Website41569411487、Notes41569411447、Docker41569411498成功，README/progress按SHA远端回读一致。
- 生产同步41569445194先验11附件再发布两个索引；教程同步41569787933成功；应用部署41569918497成功，容器Healthy，revision=7bca7ce38e8962185cd1b81b0f764a787e4483a1，镜像sha256:ae3ff54ca36b0a24b7f221bb7295b13799e10637341163c9943833f0216eedbf。线上完整版本化panel.js与仓库逐字节一致，包含新的导航邀请表达式。
- Hub七文件生产部署473a6ba8-050a-4827-abbc-9afdd43b72d7，来源7bca7ce；公开页面验证邀请码传Go/taige两条注册入口、下载/返回保留，五平台下载清单为0.1.13。示例邀请码仅用于表单填入，没有创建账号或发送邀请。
- Windows保持无代理：Go新/兼容索引200、约1.27/1.33秒，版本0.1.13、四目标、摘要匹配，包域分别Go/taige。Mac已有代理访问旧taige索引一次8秒超时，重试200/1.76秒、摘要匹配；旧域0.1.13 Windows包Range206/4096字节。成功样本不等于永久稳定，更不能推断系统HTTP代理能覆盖no_proxy旧程序。
- Mac现有0.1.12实际弹出0.1.13，点击更新后由原生更新器下载/验签/重启，AX和plist均0.1.13、codesign严格检查通过，未启用连接。升级后需重新授权，尝试授权期间有一次服务器响应异常；重试打开授权页正常，但浏览器已无登录会话，因此取消测试，未读取密码/注册/绕过验证。登录后真实复制按钮未复验，复制与二维码由现有组件6项回归及线上bundle契约保证；不宣称所有用户已升级或会话完全无感。
<!-- capybara-invitation-20261103:end -->

<!-- capybara-migration-20261103:start -->
## 2026-11-03：客户端新入口同步迁移

用户要求将客户端登录、更新地址与订阅同步迁到新入口。审计：GitHub此前最高数字稳定版0.1.11（18附件），Go官网索引仍0.1.9且包URL均为旧域；后端app_url/subscribe_url已为Go（只读配置验证41498407598），Mac已装0.1.5、Windows0.1.9。不能把Release、官网分发与客户实际版本混为一谈。

- 源码9f363204010ffb4e4a1307bc034b8fa0f4a883fa，tag capybara-v0.1.12；API/授权/账户/套餐/节点订阅/邀请/公告相对地址迁Go；帮助页新增Hub，规则模式加新域直连并保留旧域及用户规则优先级。设备存储标识与更新公钥保持原值；macOS既有二进制身份隔离仍可能需重登。
- capybara-current.json使用Go包URL，兼容capybara-latest.json保留taige.us URL；同一批签名包、两个索引均入摘要。全部附件与索引校验后才替换指针，第二索引损坏保留原有指针。安装仍由用户确认，DEB交由系统安装器。
- 本地前端75、授权/签名脚本17、Rust60通过/1钥匙串手工测试未执行、Vite构建、下载同步7项通过；工作流/笔记校验通过。下载目录更新后PHP15项151断言、教程4项、Hub静态构建通过。
- 原构建41501325119四平台成功，发布两次HTTP403。使用既有仓库权限创建固定源码标签与草稿，未扩大Actions权限或更换签名密钥。恢复流程41505949728上传19附件后因公开tag查询不返回草稿而404，未公开不完整版本；修正草稿列表查询，41506476094成功，复验四目标签名、19个附件远端摘要后正式公开[0.1.12](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.12)。恢复流程提交03b2389/1882993，README与progress按提交回读一致。
- Windows原无系统/WinHTTP/环境代理、无PAC/相关hosts/TUN进程；CI Windows包归档摘要和旧公钥验签通过，覆盖安装退出0，登记版本0.1.12，device-id/routing.json/update-check.json摘要不变，代理仍0且未自动运行。无代理Go授权页面200/0.90s；公开API先有一次15秒超时，复测200/0.92s且app_url为Go，不能外推长期稳定。
- 分发清单/教程提交4c472b97516a3179318e147589e09d71d737ab3e已推送master，README及progress从GitHub按SHA回读一致；WebsiteHomeChecks41507357535、Notes41507357576、Docker构建41507357827成功。生产安装包/双索引同步41507476628成功：11个原生附件全部下载验摘要后发布两个索引；教程同步41507939143成功，文章5更新前备份已建立。生产部署41508339859成功，容器Healthy，运行镜像sha256:37722b7b07d9eca70df17edab2bf41baa35483ed34c1502879418bc09b61b356，revision完整匹配4c472b9；不是仅触发构建。
- Hub通过现有Cloudflare Pages项目发布6文件静态包，生产部署996a7d77-5749-4920-8350-b8d9a2e69af4，构建来源4c472b9；浏览器回读5个安装选项均0.1.12，主下载Go、备份GitHub固定tag。无代理Windows实测Hub下载页200/1.77s、Go /clients 200/1.37s，均含0.1.12；新版/兼容索引200且四目标及摘要正确，包URL分别Go/taige.us。Go Windows完整包28,592,477字节，200/4.565秒，TLS验证0且SHA256等于公开Release，安装版本仍0.1.12、代理仍关闭。
- Mac官方ARM包40,934,365字节经Go固定权威IP直连下载，摘要及原公钥验签通过；保留旧app后覆盖0.1.5→0.1.12，应用标识不变，codesign严格检查通过，device-id/routing摘要不变。原生启动后使用浏览器已有账号在Go授权成功，返回客户端显示套餐和9个选择项（含6条节点及策略项），03:25手动订阅更新成功；帮助页0.1.12/最新版本，手动更新检查先有一次网络失败，03:24重试成功。Mac当前存在本机代理及fake-IP解析（curl实际198.18.*），未改动其网络设置，不能充当无代理证据；未做节点实际转发、未自动连接或切换用户系统代理。Windows与Mac覆盖安装均已验；Linux/Intel macOS仅构建与签名附件验收，未做实体安装。
- 0.1.12发布、双索引和网站/教程分发、双平台覆盖升级与Mac原生账号/订阅/更新流程已完成；没有声称全部客户已升级。旧域不可达的旧客户端必须从Hub覆盖安装一次；第三方客户端旧订阅链接需重新导入。自动多入口选路、独立更新镜像和冷启动离线恢复仍属[后续规划](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md)。沿用[更新决定](./.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)与[同源授权](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)。
<!-- capybara-migration-20261103:end -->

<!-- registration-abuse-20261103:start -->
## 2026-11-03：批量注册排查

用户反馈近期出现大量批量注册，要求查明情况及预防建议。本轮只读生产后台、运行容器设置、SQLite只读连接及Nginx日志，不执行注册/发码测试，不修改线上配置或账号。方案见[注册防护提案](./.agents/notes/implemented/feature/2026-11-03-registration-abuse-defense.md)。以下时间为Asia/Shanghai，数字为本轮快照。

- 后台全量126个账号，本月新增85个；`fldubai.com`有63个，占全部50%、本月新增74.1%。2026-11-01 22:23:17至11-03 00:57:26集中出现；11-01/02/03分别3/57/3个。11-02全站新增70个，其中该域57个。前缀多为随机字母数字，间隔分散，不能仅靠每分钟高频规则。
- SQLite独立核对63个：累计u+d、配额、余额、佣金均0；没有套餐、订单、邀请归属；last_login_ip均为空，last_login_at没有晚于创建60秒的样本。注册本身会更新last_login_at，不能据此把注册自动登录计作额外活跃，也不能由字段证明从未打开用户面板。
- 邮件表该域73条`mail.default.verify`记录，10条有error，63条无error，覆盖63个邮箱；每个账号注册前300秒内均有无错误发送记录。首次SQL误用`verify`短模板名得到0，已用表内实际完整模板名纠正，不采用首次结果。发送无错误不等于已读/真实收件人验收，配合生产邮箱校验代码和账号创建，支持正常验证码路径被自动化利用，未证明验证绕过。
- `/var/log/nginx/access.log`及`.1`中，首个同域账号前300秒起的注册接口有77次HTTP200、2次400、2次422，发码接口176次HTTP200。按数据库创建时间±2秒可匹配63次注册200；日志无邮箱/request ID，属于时间关联而非逐账号强绑定，不将全部请求都归于该批。
- 63次时间关联请求的Referer主机均为旧域taige.us（可伪造，不单独证明入口），UA声明Chrome145有47次、Chrome123有15次、其他1次；共54个原始remote_addr，其中20次请求地址位于CF网段，跳板地址0次。不能将54直接当真实攻击IP数量，也不能仅据UA认定某种工具或设备。Go专用安全日志不记录路径，无法直接用于注册端点归因；没有为本次诊断放宽日志敏感字段。
- 容器有效设置：email_verify=1；captcha_enable=0，captcha_type=turnstile；register_limit_by_ip_enable=0（闲置参数3次/60分钟）；email_whitelist_enable=0；email_gmail_limit_enable=0；invite_force=0；invite_never_expire=1；try_out_plan_id=0。后台加载完成后的开关与容器回读一致；加载中默认false不作为证据。
- 生产RegisterService/发码CommController/Kernel SHA256分别以0b228654、e9b28647、7ad19775开头，与本地文件完全一致。代码确认IP限制只计成功注册且get/put非原子；发码冷却只按邮箱，未加IP额度；注册失败验证无独立尝试次数上限，API全局throttle注释。非原子计数是独立防护缺口，本次没有启用该开关，不能称已被利用。

结论：高度符合自动收码批量占号，当前可见影响为账号/增长统计污染及验证码发送资源消耗，未见该批试用流量、订单或佣金获利。无法确定操作者身份、最终用途、临时邮箱供应商或完整真实IP分布；新域切流不构成本次起因证据。

后续建议：先修正/验证代理身份链；对集中滥用域定点限制新注册/新用户发码并保留正常用户申诉与回退；启用基础IP限制并补足跨来源域信号、发码额度和验证码失败限额、原子并发控制；Turnstile需先验证域名/token单次消费/慢网恢复，避免重现10-21循环。后台现有白名单不等于支持定点黑名单；以下是诊断阶段建议，后续实施见下段。保留现有账号，不批量删除、不自动封禁。

本轮仅新增诊断文档和提案，相关检查为笔记结构、链接、diff及GitHub精确SHA回读；无业务代码、应用构建、版本号更新、GitHub Release或生产部署。中文文档提交推送master，保留其他任务暂存/未暂存改动；提交及回读结果由本次交付说明报告。

## 2026-11-03：注册防护实施

用户明确“这些都弄上吧”，本轮实施并上线；原诊断快照保留，后续数字不覆盖历史。核心提交 `5d40b6b`，持久快照修正 `89b2f90`，审计请求关联修正 `e048abc`；均沿master提交推送，保留其他任务的暂存/未暂存改动。

- 规则：发码IP 5/10分钟、20/小时、50/天；邮箱1/分钟、5/小时、10/天。注册请求IP 10/分钟、60/小时、100/天；验证成功前预占3名额/小时、10名额/天；每邮箱5次验证码校验/5分钟，重发不重置。Redis锁下正确码先消费再写库，失败下游保留名额。
- `fldubai.com` 只限制新注册/新用户发码，支持精确邮箱例外；已有用户登录/恢复、停止新注册时的找回均有回归。未删除或封禁原63个账号，未改变订单、额度和付费权益。
- CF控制台确认原widget仅board.taige.us，已补齐taige.us/capybarago.uk并保存为3个主机名，托管模式和密钥不变。Turnstile启用，服务端核验hostname/action及短超时，组件失败/过期等待明确重试，不自动循环reset；机器接口不叠加挑战。
- taige跳板与board源站已备份、校验并reload；board配置SHA由e2f2991f变为0bdb8070，relay由9cfef765变为1a7fdf5c。CF官方15个IPv4和7个IPv6网段核对一致。[来源链验收](https://github.com/nanashiwang/Xboard/actions/runs/41505393950)成功：三个公网域、三条直连伪造头、两条跳板伪造头，共8组路径的IP/HTTPS/host均经已安装Laravel断言通过；临时诊断全部清理。公网实测强制IPv4，IPv6只覆盖配置/单测。此前taige公网伪造头探针403，普通公网请求通过；不把边缘拒绝当应用来源解析结果。
- 本地真实Redis及8进程并发回归、前端和代理测试通过。最终[安全CI](https://github.com/nanashiwang/Xboard/actions/runs/41509801515)为25项191断言、前端5项、代理转换3项；包含配置幂等、冲突回退、一次性码、跨IP/邮箱额度和完整HTTP请求审计。最初CI因Redis健康检查命令的单引号失败，改双引号后重跑成功。另有桌面专项84项923断言、1项跳过，不作为该跳过能力的验收。
- [双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/41509801492)发布成功，[最终部署](https://github.com/nanashiwang/Xboard/actions/runs/41510715926)确认运行revision `e048abc9345d1196c730ba67eeb11f8065bc3363`，资源版本 `20261103-e048abc`。首次部署曾被latest与目标SHA不一致的校验阻止，未在不匹配时重启；后续使用经核对的精确版本部署。网站沿用镜像版本发布，没有独立GitHub Release；本任务未发布客户端，其他任务的客户端版本独立记录。
- [策略应用](https://github.com/nanashiwang/Xboard/actions/runs/41506268941)成功，镜像重建后的[最终公网验收](https://github.com/nanashiwang/Xboard/actions/runs/41510975229)再次成功：三域各两个受限域请求403，两次缺token400，第六个同IP发码请求429；九条审计包含请求ID，验证码缺失原因明确，零测试账号/邮件，当前受限域账号67。后续[只读观察](https://github.com/nanashiwang/Xboard/actions/runs/41511722007)确认：较初始快照新增的4个均早于策略启用；最后注册为北京时间02:29:51，策略03:03:48启用，截至03:38:11启用后新增0，仅代表约34分钟观察窗口。生产发现FormRequest复制导致详细原因/账号ID未回传原始请求，已修正并追加HTTP回归；没有仅以HTTP200作业务验收。
- 已核实生产只挂载storage/logs等子目录；回退快照改放其独立0700目录，文件0600，容器重建后仍存在。参数回退有当前值冲突保护。审计保留7天，单域1小时8个成功注册仅警告；上线7天后09:00调度提示复核，域规则不自动失效，不发送外部告警。
- 本地完整界面模拟发送→注册取得两个独立token，失败/过期能清理状态，未发真实邮件/建号。CLI静态app.version仍为1.0.0，不作为发布证据；页面资源已回读20261103-e048abc。正式浏览器测试经用户单独授权，实际Turnstile组件显示并回调，后端记录两次受限邮箱发码403，零账号/零邮件；初次空白弹层刷新后能显示验证并退出，未证明历史循环的唯一原因，也未完成真实邮箱收信→建号→桌面返回。后续需观察正常转化和误拦截，必要时调整共享出口额度或精确邮箱例外。

[实施决定](./.agents/notes/implemented/feature/2026-11-03-registration-abuse-defense.md)、[额度与回退](./scripts/security/README.md)。README、能力地图与本记录同步；最终文档提交完成后按该SHA从GitHub回读README/progress-log核对，结果在交付回复中报告。
<!-- registration-abuse-20261103:end -->

<!-- capybara-panel-update-20261103:start -->
## 2026-11-03：登录加载优化与地址通知

用户授权实施提前加载、版本化静态缓存、立即显示加载与重试，并向所有客户发送导航地址更新邮件。方案取舍见[加载决定](./.agents/notes/implemented/bug-fix/2026-11-03-panel-startup-latency.md)和[通知决定](./.agents/notes/implemented/process/2026-11-03-hub-address-notification.md)。

- 实现：Go按钮页modulepreload登录主包，启动器内联；固定三项公开资源SHA256 URL、一年public immutable、ETag/304，错误哈希或路径404。HTML/API/订阅保持私有边界；hash/popstate/BFCache契约保留。加载状态、10秒提示、失败和原URL重试，实际控件出现后隐藏；浏览器复核补修pageshow/hash事件不能覆盖错误提示。
- 本地：Node10项、PHP相关40项/307断言、Blade编译、actionlint、最终45篇笔记及相对链接检查通过；通知限流追加专项5项/31断言通过。Chrome正常进入/返回、隔离未登录表单、12秒延迟后恢复和503错误/重试通过。Docker actionlint镜像拉取超时后用Go同版完成校验。
- CI：实现提交1bb069f，补修d7b4659；最终[Website Home Checks 41488328389](https://github.com/nanashiwang/Xboard/actions/runs/41488328389)、[笔记41488328281](https://github.com/nanashiwang/Xboard/actions/runs/41488328281)、[节点检查41488328165](https://github.com/nanashiwang/Xboard/actions/runs/41488328165)成功；邮件代码[Mail Reminder Checks 41487938347](https://github.com/nanashiwang/Xboard/actions/runs/41487938347)成功。
- 构建：[Docker41488327678](https://github.com/nanashiwang/Xboard/actions/runs/41488327678)成功，GHCR d7b4659 manifest含linux/amd64与linux/arm64，摘要分别6087b680…/c32dbb7d…。网站沿用镜像版本流程，无网站GitHub Release流程；客户端0.1.9未变，无新安装包或客户端Release。
- 生产：[Deploy41489054959](https://github.com/nanashiwang/Xboard/actions/runs/41489054959)成功，部署前SQLite在线备份已验证，迁移Nothing to migrate；容器Healthy，运行revision `d7b465932c455eebc323d2dc68263b653bd5a1d1`，公开页面版本 `20261103-d7b4659`。源站/跳板/橙云配置未改变。
- 无代理验收：01:10 Windows系统代理0、无PAC/代理环境变量/代理进程、WinHTTP直连、WLAN且相关hosts0；01:16普通DNS连接155.103.118.155，严格TLS首页200/0.929秒、主包200/1.325秒（gzip434231字节，解压1420663，SHA25669ff1e68…匹配），If-None-Match304/0.325秒零正文。HTMLno-cache/private，主包immutable/max-age31536000/public，预载和实际脚本URL相同。随后Hub无代理严格TLS返回200/1.684秒，内容匹配导航页。短样本不证明长期稳定或三网可用。
- 真实浏览器：正式Go按钮→加载提示→已有登录会话仪表盘、返回入口通过；未登录表单及慢/失败场景在隔离环境完成，不把已有会话跳转写成正式未登录验收。没有提交账号/付款操作或清理用户会话。
- 邮件：预检41488124408为126个有效邮箱；上线后预检41489531584为127，首发冻结127个唯一有效注册邮箱，无无效/重复。主题“卡皮巴拉访问地址更新｜请收藏新导航页”，正文/按钮指向https://capybarahub.fyi/，原账号套餐不变，仅承诺持续优化。每批25，初始间隔0.5秒，遇到454后降速至3秒；仅明确454 Throttling failure: Rate exceeded、无成功日志允许一次补发，daily/quota/不确定结果不重试；成功检查点与MailLog核对，重复调用跳过成功，不确定结果不盲目重发，邮箱未导出。
- 发信结果：首次41489770055接受25封、41491621983累计50；41492197723累计71后遇1封454而暂停，41495149573安全词表确认为速率限制，dfb56e7降为3秒并允许明确拒绝补发一次。后续分批发送，最终[工作流41496643556](https://github.com/nanashiwang/Xboard/actions/runs/41496643556)确认快照127、sent=127、pending=0、SMTP成功日志127、历史454错误1条已恢复，最终无failed/uncertain/changed。发送期间新增注册邮箱不补入本次快照；SMTP接受不等于全部收件箱送达，后续退信仍可能发生。
- 提交与回读：实现1bb069f/d7b4659及通知运维6a507aa/57b7cff/f75fb6d/dfb56e7已push master，各提交README/progress均按精确SHA从GitHub回读一致；其中运维提交[skip ci]，活动专项本地5项/31断言及生产工作流单独验收，未重新部署应用。本次收尾只补验证记录并使用[skip ci]，不重建相同应用；保留无关暂存/未暂存改动，最终提交后再核对远端文档。

后续：独立线路超时与原生客户端多入口恢复仍是单独工作项；未承诺当前客户端自动换域或已完成长期三网稳定性验收。
<!-- capybara-panel-update-20261103:end -->

<!-- capybara-login-latency-20261103:start -->
## 2026-11-03：点击进入官网后登录页显示延迟

用户反馈导航顺畅、Go界面慢，进一步确认发生在点击“进入官网”后、登录页出现前。只读检查当前代码、真实浏览器DOM/错误日志、同一无代理Windows和跳板，不修改生产或用户代理/DNS。

- 链路：home.js通过popstate/hashchange检测home/panel切换后location.reload；新文档defer加载home.js，再动态注入module umi.js。模板未为umi.js设置预加载；入口CSS在panel模式隐藏按钮，app初始只有noscript，因此脚本未到达时缺少进度反馈。错误提示只有main.onerror触发后出现。
- 资源：仓库主JS1420663字节。当前浏览器实际脚本均为同源，引导/主JS/desktop-login-return/gift-card/client-download-entry，未见外部验证码脚本；本次错误日志为空，不能把minified文件里存在的第三方URL误判成实际阻塞请求。
- 配置：登录组件在挂载生命周期启动guest/comm/config，但未将该请求await为根应用挂载条件；不能把接口耗时机械叠加为登录表单必然等待时间。有历史登录态时另有用户鉴权路由分支，本轮未验真实账户分支。
- Windows00:34起：再次确认ProxyEnable=0/PAC未设/代理环境变量0，所有探针no_proxy并保留证书校验。Go首页200/0.805s（TLS0.473s），主JS200/2.445s（首字节0.748s、gzip433928字节），公开配置200/0.774s，均连接155.103.118.155。Hub首轮TCP连接5秒超时，随后HEAD200；用户浏览器导航快的体验不被单台探针否定，缓存或连接复用只是可能解释，没有观测用户缓存命中。
- 当前HEAD：Hub首页Cache-Control public,max-age=300、CF-Cache-Status DYNAMIC；Go首页no-cache,private；Go主JS有gzip/Vary，但无Cache-Control、ETag、Last-Modified。这里只确认缺少显式资源缓存策略，不声称所有浏览器必定每次重新下载。
- 跳板侧：首次SSH建连超时，复测成功，负载约0.22/0.20/0.20。到源站首页/API约0.227s/0.249s、JS1.42MB约0.642s；经本机跳板首页/API约0.109s/0.262s、压缩JS约4.728s（首字节0.095s）。小请求未见持续后台排队，但完整资源传输仍有慢样本；非同时同连接的短样本不足以定位客户端公网、跳板回源、压缩或传输中的单一根因。

结论：已确认按钮后整页刷新与动态主脚本构成串行依赖、较大启动资源、缺少明确静态缓存和等待反馈；前轮15–25秒超时会进一步放大等待。不能据此声称全部延迟都由1.42MB或某台服务器造成。后续优先版本化静态缓存/提前加载主脚本/可见等待与失败恢复；若调整整页切换，需要保留已有history/popstate/hash/BFCache回归。账号API、订阅、授权和支付不得进入公共缓存。独立线路与客户端恢复仍是另一工作项。

本轮记录到README、能力地图及[现有入口决定](./.agents/notes/implemented/architecture/2026-11-02-go-direct-relay.md)，仅诊断文档；笔记/相对链接检查后中文commit、push master，并按精确SHA回读README/progress。生产应用仍0a068f7、客户端0.1.9，无新构建、Release或部署；保留其他暂存/未暂存改动。
<!-- capybara-login-latency-20261103:end -->

<!-- capybara-go-relay-20261103:start -->
## 2026-11-03：Go 应用关闭橙云并切至跳板

用户在无代理实测后决定无需橙云、直接使用跳板；本轮只接管 capybarago.uk 的网络入口。导航仍为 Pages，taige/board、节点、数据库、app_url/subscribe_url、支付回调和原生客户端不变。按钮只是浏览器流程，不被当作防封措施。[新决定](./.agents/notes/implemented/architecture/2026-11-02-go-direct-relay.md)局部替代双域上线时 Go 的橙云路线，与旧跳板笔记互链。

- 代码：48be90b52a5b018b4ea69a00e7d5d8d0b6350951 已推 master，新增独立 Go vhost、安装/回退工具、源站包装器与手动工作流，沿用固定主机密钥和既有 GitHub SSH Secret。25项运维测试、actionlint与42篇笔记结构检查通过；ops提交 [skip ci]，没有重建应用镜像。
- 源站：[prepare 41477599967](https://github.com/nanashiwang/Xboard/actions/runs/41477599967)、[apply 41479708849](https://github.com/nanashiwang/Xboard/actions/runs/41479708849)、[verify 41479914730](https://github.com/nanashiwang/Xboard/actions/runs/41479914730) 全部成功，prepare/verify详细日志已回读。Go 配置 SHA 从3572ede7…变为de452e97…，仅增加对155.103.118.155的信任；直接源站与跳板伪造头对照均符合Laravel真实IP/HTTPS/Host，origin_acme_fallback和diagnostic_cleaned为true。
- 跳板：新增 /etc/nginx/sites-enabled/capybarago.uk，配置SHA256 5d4c40ec957e815e26feedbf23c25aceba15adacb74a6fd42b8f39d12536beb7；既有13份vhost配置哈希不变。nginx检查/重载完成；首次重载后的探针报curl35 unrecognized name，稍后不改配置严格复验五项全部通过。没有独立证实暂态根因，未绕过证书校验。
- 证书：复用既有ACME账号，DNS-01签发跳板独立Go证书，到期2027-01-31；临时TXT从权威核对后完成签发，随后删除。切流后 certbot reconfigure 成功模拟并保存webroot配置，路径/HTTP-01回读一致，timer active，nginx deploy hooks存在；源站保留独立续期及转发路径，不复制私钥。
- DNS：控制台保存 A155.103.118.155 / 仅DNS / TTL自动并回读；brianna、kenneth权威和1.1.1.1均返回A/TTL300，无AAAA。普通Windows请求确认remote_ip为跳板；没有改本机DNS/hosts/代理。
- 固定IP预检：严格TLS首页200约2.24s/0.92s、API200约0.74s/0.86s、安装包Range206约0.70s；完整主JS初次25秒无响应，复验成功3.62s/2.54s，解压1420663字节。后一轮安装包15秒超时，保留失败而非只列成功。JS的独立Range探针返回200且触发8192字节上限，不能宣称JS支持Range；安装器Range验收另有206证据。
- 切流后普通解析：首轮首页200/1.02s、安装器206/0.73s，API15秒、JS25秒超时。随后JS普通域名严格HTTPS完整成功约1.94s。Windows自带curl不支持HTTP/2，故不能把这一波动归因于HTTP/2；没有改网络协议或关闭证书校验。
- 最终普通域名同连接顺序请求：首页200/0.857s、API200/0.278s、JS200/1.975s，三个remote_ip均155.103.118.155；API为Go app_url，JS解压1420663字节，SHA256 69ff1e68dd44b84f803e631367b6fc9dfd52e79d049067fa52cfa859031f20dc 与发布源一致。后两请求复用连接；这是成功样本，不抹除前序新连接超时。
- UI与边界：实际浏览器打开Go按钮并进入正式登录页，Hub导航仍显示正式应用/下载入口；截图保存本地。浏览器所在Mac不能代替Windows无代理证据；未做真实账户登录、权益/支付/节点验收，也未完整下载/安装客户端。旧客户端0.1.9仍固定旧域，恢复提案保持proposed。

结论：已按用户要求完成DNS-only跳板切流、证书和回源运维；当前可直连，但间歇超时仍存在，不能声称已解决长期稳定性或三网可达。后续需第二国内接入网络对照、独立备用入口及客户端恢复实施；不将反复重试直至成功当作稳定性验收。[回退说明](./docs/zh-CN/installation/website-relay.md#go-应用直连跳板2026-11-03)可恢复 Go A107.173.191.23+橙云。生产应用revision仍0a068f7、无新Release；本轮中文提交push master并按最终SHA回读README/progress，其他暂存/未暂存工作保留。
<!-- capybara-go-relay-20261103:end -->

<!-- capybara-direct-check-20261102:start -->
## 2026-11-02：新双域 Windows 无代理验收

用户要求使用没有代理的电脑验证新入口。23:39–23:45（北京时间）通过既有固定 SSH 主机验证连接同局域网 Windows PRESSURE；未启停客户端、修改 DNS/hosts/代理、改 Cloudflare 或生产。

- 环境：ProxyEnable=0，PAC 未配置，WinHTTP 明确 Direct access，无 HTTP/HTTPS/ALL/NO_PROXY 环境变量；仅 Intel WLAN Up，无 Mihomo/Clash/v2ray/sing-box/xray 进程，默认 v4/v6 路由均为 WLAN。相关 hosts 条目 0。每个 HTTP 探针显式 --noproxy '*'，保留 Schannel 证书验证，未使用 insecure 或吊销检查绕过。
- DNS：Hub A 为 172.67.177.150 / 104.21.43.92，Go A 为 172.67.198.242 / 104.21.58.28，均有对应 Cloudflare AAAA。旧 taige A 仍为 46.82.174.69，普通直连超时；不把新域当前 Cloudflare 地址归为旧域同样的污染。
- 第一轮默认解析：Hub 首页 200、2.46s，下载页 308 → 200、1.60s，正文匹配正式内容；Go 首页 200、5.46s，包含进入按钮。Go 公开 API、主脚本、安装包 Range 与旧域请求均在约 6 秒连接阶段超时。并行初测后又做顺序复测，未以单次结果判定稳定。
- 固定 IP 对照（保留域名/SNI/证书）：Go 172 地址首页 200、3.33s；104 地址首页超时，但相同 104 地址公开 API 随后 200、1.13s，JSON 中 app_url=https://capybarago.uk。两个指定 IPv6 首页均在约 6 秒超时；不能据此将 IPv6 关闭视为充分修复，因为 IPv4 同样有成功及超时。
- 顺序默认复测：Hub 0.96s/200 后一轮约 5 秒连接超时；Go 一轮通过 IPv6 完成 TLS 后 8 秒无响应，下一轮通过 IPv4 1.60s/200。详细连接跟踪确认 curl 同时尝试正常解析出的 v6/v4 地址，并非使用本机代理。
- 延长等待：强制 IPv4 获取 /theme/Xboard/assets/umi.js，TCP 0.23s、TLS 0.75s，20 秒仍无响应字节，故**登录主脚本及完整无代理登录流程未验收通过**。随后同一 172 地址 Windows 安装器 Range 0–4095 返回 206，1.52s、4096 字节，Content-Range 总大小 28593366 匹配发布清单；不代表完整包已下载/安装。
- 对照：百度严格 HTTPS 连续 2 次 200，约 0.36s/0.15s，使用本地 IPv6；网关 ping 8/8 无丢包，1–3ms、均值2ms。这些短样本不支持“本机完全断网”或“所有 IPv6 不通”；不能据其精确定位运营商、跨境路由、CF 边缘或中间设备。

结论：两个新域**可以出现无代理直连成功，但目前不稳定，完整应用使用尚未恢复验收**。证据不同于旧 taige 固定 IP 后立即 TLS 重置的表现，不能直接判定新域已被同样方式封锁。下一步应核对另一国内网络/运营商及独立应用服务路径，继续按[双域实施边界](./.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md)和[容错提案](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md)推进；当前只报告单台机器、单条接入网络的短时结果，不承诺三网稳定。

测试证据仅保留脱敏状态、地址和指标，不保存凭据或用户数据。记录到 README、能力地图与已有实施笔记；文档/相对链接和笔记检查后中文提交、push master，并按精确 SHA 回读 README/progress。仅诊断文档更新，沿用 [skip ci]，无新镜像、版本、Release 或部署，既有暂存/未暂存工作保留。
<!-- capybara-direct-check-20261102:end -->

<!-- capybara-cloud-entry-20261102:start -->
## 2026-11-02：双域云端上线

用户明确要求直接上线，授权从本地预览进入生产部署。生产仍在 107.173.191.23，同一 Xboard 数据源、容器端口 127.0.0.1:7001。新增 Go vhost，原 taige 配置 SHA256 `4625d1ef7e981fa42365fdde775bcd37605c6256835a5f9e166b8d8118bd5029` 保持不变；旧域、支付通知地址、节点和独享出口未迁移。

- 应用：Go 根网页使用单按钮，保留原 hash 生命周期、历史跳转和深链接；WebsiteEntryService 允许已确认自有域名，safe_mode 继续拒绝未知域。机器 API、订阅、桌面授权、下载和回调不经过按钮。运行镜像 `20261102-0a068f7`，完整 revision `0a068f78a70e3c36bff118a55ef75d5bdbc716e6`。
- 导航：Cloudflare Pages 项目 capybarahub，部署 `9156107f-1a62-4077-bebf-8e89f87b51f7`，[正式导航](https://capybarahub.fyi/) 的 CNAME 指向 capybarahub.pages.dev，控制台回读「活动 / SSL 已启用」。六个静态文件无模拟登录、下载按钮或 API 依赖；独立下载页列出五种当前 0.1.9 安装包、Go 主链和 GitHub Release 备用链接。首次 Sites 归档上传失败，未产生版本/公开部署，已切 Pages；私有草稿不是生产依赖。
- 域名：Go A → 107.173.191.23、橙云、TTL 自动；源站证书和续期计时器通过验证，Cloudflare 保存并回读「完全（严格）」。运维复用既有 SSH Secret、固定主机公钥、生产互斥组和 ACME 账号；源配置漂移拒绝继续，nginx 失败恢复配置。
- 主链接：[promote 41471128961](https://github.com/nanashiwang/Xboard/actions/runs/41471128961) 成功；仅将 app_url/subscribe_url 从 taige 改为 Go，原值受控备份，Octane 已重载。公网公开配置另实测返回 https://capybarago.uk；支付 notify_domain 保留。运行时读取数据库配置，不改 APP_URL 文件或客户端更新索引。
- 本地验证：PHP 首页/下载 21 测试、198 断言；前端 6 测试；域名运维最终 7 测试；模板缓存、actionlint、笔记与相对链接检查通过。首次 Go 测试误匹配营销 meta，已独立描述并复验。受控设置切换、非预期旧值拒绝、回退及私有备份权限有专项覆盖。
- CI / 部署：[网站检查 41466038013](https://github.com/nanashiwang/Xboard/actions/runs/41466038013)、工作流/管理脚本/邮件/探针检查及[双架构镜像 41466037953](https://github.com/nanashiwang/Xboard/actions/runs/41466037953) 成功；[Production Deploy 41468674095](https://github.com/nanashiwang/Xboard/actions/runs/41468674095) 输出运行 revision 为 0a068f7。
- 生产验收：首次 activate 41469142675 已签发证书并通过 nginx 重载，随后立即回环 TLS 探针报 issuer 错误而运行失败；[稍后原探针复验 41470464617](https://github.com/nanashiwang/Xboard/actions/runs/41470464617) 五项均通过，计时器 active。该暂态根因未独立证实，没有跳过证书校验；后续探针改用已验证的实际源站地址。主链接切换后的[最终 verify 41471413646](https://github.com/nanashiwang/Xboard/actions/runs/41471413646) 成功。
- 公网与 UI：实际点击 Hub → Go 蓝色按钮 → 正式登录页，独立下载页面与返回导航通过；新域公开 API 为 JSON，desktop/login 不含按钮，board 原首页保留。五种安装包的 Range 为 206，Content-Range 大小均匹配清单；Hub 五项、Go 40 项 SHA256 清单匹配仓库记录。未重新完整下载所有包、未进行安装或使用真实凭据登录/支付。
- 网络边界：Mac 请求 GitHub、新站部分 URL 和旧 taige 出现间歇超时，浏览器/换路径有成功样本；源站最终检查成功不能代表大陆三网稳定。未修改用户代理，也未做新的干净 Windows 直连验收。旧客户端仍硬编码 taige.us，网站上线不等于恢复版或自动切换；未改客户端版本、节点身份、未发客户通知。
- 提交：代码 0a068f7、主域运维 22b98e7、探针 465cde3 均中文提交并推送 master；后续运维/文档用 [skip ci]，运行镜像仍为 0a068f7。本次没有新客户端版本或 GitHub Release；现有安装包仍来自 capybara-v0.1.9。完成时按精确提交回读 GitHub README/progress，回读结果另在任务回复报告。

[实施决定](./.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md) 已转 implemented；[客户端恢复](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md) 保持 proposed。下方预览记录保留为上线前历史。
<!-- capybara-cloud-entry-20261102:end -->

<!-- capybara-domain-preview-20261102:start -->
## 2026-11-02：Hub 导航与 Go 应用入口预览

用户提供两个新域名及三毛导航/应用站参考，随后明确「先完善方案和页面预览」；截图纠正了首次访问的含义：Go 根页为白底、仅一个蓝色「点击进入官网」按钮，而非直接 dashboard 或只有 Logo。按该要求交付独立静态四页预览，复用卡皮巴拉图标，不复制参考站的新老账号隔离。

- 方案：Hub 为不依赖应用 API/数据库的静态导航和未来独立恢复分发；Go 根页按钮进入现有 hash 登录/用户中心；机器 API、订阅、桌面授权、下载与回调直接访问。用户、套餐、订单和节点出口继续复用，旧域先兼容。见[双域 proposed 笔记](./.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md)；原恢复提案与官网决定已互链。
- 当前证据：参考导航页已实际读取和浏览器查看；参考应用在现有会话中直接进入 dashboard，首次按钮形式以用户后附截图为准。Google DoH 查得两新域使用相同 Cloudflare NS；Go A 查询无 Answer，Hub A 查询超时，因此未声称新域已上线或网络独立。
- 预览：Hub → Go → 登录衔接可点击；下载与登录按钮只弹出「预览」说明，无账号提交或安装包请求。导航/入口本身无脚本依赖，静态资源全部本地。原图浏览器书签和账号信息没有进入仓库。
- 验证：本机 HTTP 200，桌面/390 像素导航截图、四页 320 像素宽度无横向溢出、FAQ 展开、登录与下载预览提示通过；还核对 readonly 输入、HTML 相对资源与锚点、JS 语法及笔记结构。浏览器禁止 file 协议导航，未尝试绕过；真实 UI 验证使用回环 HTTP，静态文件另交付用户自行打开。未验收生产登录、订阅、支付、更新或新域可达性。

本轮仅文档与本地预览产物，未改生产、DNS/证书、原应用模板或客户端。沿用文档/设计提交 `[skip ci]`，无业务构建、新版本或 Release；中文提交与 master 推送后回读 GitHub 精确 SHA 的 README/progress。预览范围内的验证、提交与回读结果在聊天报告，其他暂存/未暂存修改保持原归属。

### 导航精简反馈

用户要求移除导航页的账号说明、帮助标题与三项问答、品牌页脚和“交互预览，尚未上线”。已删除对应区块，并移除指向已删除帮助区的访问帮助卡片；客户端下载改为单列横向卡片。应用入口、Go 单按钮页、登录与下载示意保持原流程。更新[预览说明](./docs/previews/capybara-entry/README.md)和[双域提案](./.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md)，方案仍为 proposed。

本轮验收：桌面及 390/320 像素导航布局、应用和下载入口、相对资源与无失效帮助锚点；笔记结构和差异检查通过。仅精简本地预览，无生产部署、客户端更新、版本或 Release；中文提交推送 master 后按 SHA 回读 README/progress，结果在聊天报告。此前原版 FAQ 的验收记录保留为历史证据。
<!-- capybara-domain-preview-20261102:end -->

<!-- client-stability-plan-20261102:start -->
## 2026-11-02：长期稳定方案细化

用户反馈真实橙云试验无效，要求特别稳定的长期方案。复读当前 account/updates/notices 与能力地图：账号固定主域，公告沿用账号 ORIGIN；更新只有一个索引且包域白名单仅 taige.us，普通网络失败缺少独立冷启动恢复。补强[原 proposed 提案](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md#长期稳定方案与交付门槛)，保留之前恢复边界与原节点/网站决策。

- 推荐长期目标：两个独立注册域/网络服务入口 + 两个独立静态恢复分发入口；两条不同主域/网络节点入口；客户端自动切换、签名清单更新、有界缓存恢复。网站故障不清登录或重启健康核心；同出口入口切换不擅自改变独享 IP。
- 分阶段：先验真实恢复路径并交付一次覆盖升级；再补双恢复源、冷启动缓存和节点入口冗余；后续独立实施双应用与单写主备数据层。仓库备份脚本按 SQLite 工作，本轮未查生产 DB，先核对再迁移，不能直接复制单机部署作为双活。
- 建议指标：备用健康时入口切换 P95 ≤5 秒；缓存许可最多24小时且不超过套餐有效期；滚动30天端到端成功率目标≥99.9%，三网分开报告。均为未测目标，不是现有能力或可用性承诺；故障演练、至少七天三网观察、分批发布是推广门槛。
- 本轮在线核对 Tauri updater、TUF 元数据、RFC 8305/9110 与 SQLite 网络文件官方说明，链接集中在提案；没有选择/购买供应商或给出未经核价的月费。重点保留索引与包双故障处理、签名/回滚保护、刷新令牌未知结果和后端单点边界。

本轮仅文档，未改 DNS/服务器/客户端、未发送邮件、未设置监控周期任务。笔记结构、相对链接和任务差异检查后中文提交并推送 master；README/progress 按提交 SHA 从 GitHub 回读，结果在聊天交付。无业务构建、版本号或 Release；现有未提交内容保留。
<!-- client-stability-plan-20261102:end -->

<!-- taige-orange-trial-20261102:start -->
## 2026-11-02：主域橙云代理试验

用户明确要求切为橙云自行测试。14:00 左右（北京时间），在 Cloudflare 控制台将 `taige.us A 155.103.118.155 / 仅 DNS / TTL 自动` 改为「已代理」，随后刷新页面回读成功。只改代理开关；board、节点域名、源站地址、服务器配置、客户端与更新版本均未改变。沿用[网站入口决定](./.agents/notes/implemented/architecture/2026-10-22-website-flawless-relay.md)，本次为可回退试验。

- 权威 DNS：A 为 `172.67.132.124`、`104.21.13.31`，AAAA 为 `2606:4700:3032::ac43:847c`、`2606:4700:3037::6815:d1f`，TTL 300 秒；AAAA 是代理生成，不是新增源站记录。
- 14:01 无代理 Windows：普通访问约 6 秒超时；固定 `172.67.132.124` 保留主域 SNI，TCP 0.205 秒，TLS 0.271 秒重置（curl 35）。同 IP 的 board 严格 TLS、HTTP 200，总计 1.078 秒。未改 Windows DNS、hosts 或代理。
- 14:03 当前 Mac 的 TUN/代理路径：指定同 CF 地址，首页、公开配置、更新索引均严格 TLS/HTTP 200，Server 为 Cloudflare；索引版本 0.1.9。先前不指定 IP 的 nginx 200 可能沿用旧 DNS 路径，不用它证明橙云回源。
- 结论与后续：代理配置已真实生效，现有国内直连失败未消失。保留配置供用户测试，待收集用户网站/客户端结果；实际登录、订阅、支付、安装包完整下载、CF→跳板真实 IP 与续期链未复验，不能沿用原灰云验收作保证。长期保留前应核对新增 CF 一跳对真实 IP/限流的影响；本轮不扩展服务器信任。

回退本次试验只需关闭该记录的代理开关，保留 `155.103.118.155` 与 TTL 自动，再核对权威解析和缓存收敛；不套用 10 月迁移时同时换回源站 IP 的旧方案。变更前后记录和控制台截图保存在本地临时证据目录，未纳入仓库。

文档执行工作流结构校验、差异空白检查、回读及新增相对链接检查后提交；仅本轮文件进入提交，保留其他暂存/未暂存内容。沿用纯文档 `[skip ci]`，未运行应用构建、未新增版本或 GitHub Release。中文提交、push 与 GitHub 精确 SHA 回读在完成后报告，不将 DNS 保存等同于业务恢复。
<!-- taige-orange-trial-20261102:end -->

<!-- client-resilience-plan-20261102:start -->
## 2026-11-02：客户端恢复与多入口规划

用户在域名诊断后报告客户端无法连接，要求合理规划并尽可能不影响客户体验。本轮核对 account/main/nodes/subscription/updates、浏览器授权、客户端配置及服务端令牌轮换，不以主域故障替代此次客户端版本/具体节点的现场诊断。

- 已确认：账号 API 固定 taige.us、no_proxy；未连接先在线同步；当前自动刷新普通失败保留运行内核，但启动不加载独立离线配置。更新索引、安装包白名单和官网跳转仍依赖主域，旧版彻底失联不能仅靠镜像网页自动修复。
- 现有安全/权限边界：刷新令牌重复使用会撤销整组，不能为了快速切线并发或盲目重放；续期只按 HTTP 401/403 清理会话可能混淆边缘响应，列为恢复版需改进事项，尚未声称发生于本次用户故障。
- 方案顺序：P0 验证备用网页/完整下载及真实节点 → P1 统一可信多入口与覆盖升级的恢复版本 → P2 持久配置/短期签名离线许可 → P3 可独立获取的签名入口清单与国内持续监测。复用账号、订阅、Mihomo、更新签名和发布流程，暂不建设多主数据库、不随控制切线更换固定出口。
- 体验目标：已有健康连接不因控制故障重启内核，旧版用户尽量一次覆盖升级；新用户自动选可达入口，网页换域或已失效凭据可能仍需一次授权。只改 DNS/IP、给客户端换成另一单域、让用户改系统配置均不能满足长期目标。
- 技术依据另核对 Tauri 官方更新文档、RFC 8305 和 RFC 9110，引用及现有笔记审计收在[提案](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md)。提案保持 proposed，明确未知结果的写请求不重放、缓存到期/撤权边界、双栈失败、包下载故障及滚动发布验收。

规划文档按笔记结构、内部链接及新增锚点检查后中文提交推送 master，纯文档沿用 `[skip ci]`；推送后按提交 SHA 从 GitHub 回读 README/progress。未跑业务构建、未发新版/Release、未部署或发送客户消息；没有把上述规划记为现成能力，原暂存和未暂存改动保持原归属。实际检查、提交与远端回读结果在本轮聊天报告。
追加更新可达性核验：Windows 卸载登记读取到 Capybara 0.1.9；从 GitHub 精确读取 capybara-v0.1.9 的 account.rs / updates.rs，确认 API 与更新索引固定 taige.us、no_proxy，安装包仅允许 taige.us。该 Windows 对原更新索引连接超时；--resolve 固定 155.103.118.155 后约 0.21 秒 TCP 建立、约 0.26 秒 TLS 重置；固定 board 的可达 IPv4 取得 HTTP 200 并解析索引，版本仍 0.1.9，四个平台 URL 均回到 taige.us。索引有签名字段不等于包下载/验签已完成，本轮未下载或安装。当前发布机制为每 6 小时自动检查、用户确认后安装；主域不可达者收不到新版提示，不能宣称发布新版即可自动触达。最小恢复范围仍是可信 API/网页/索引/安装包备用入口一起落地，再在故障 Windows 上覆盖升级验收；已失联旧版需要一次可达渠道交付，尚未制作修复版或改生产更新源。

追加客户触达核对：用户追问如何让客户知道。源码 UserController.sendMail 支持 selected/filtered/all 范围，使用 notify 模板投递 send_email_mass 队列；Horizon 配置包含该队列，SendEmailJob 使用既有 SMTP MailService。此为源码能力核对，未读取客户地址、未验证生产队列/SMTP投递、未发送任何邮件。桌面 fetch_notices 复用 account::ORIGIN 与 no_proxy HTTP，因此主域阻断时新公告也不可达，没有独立 OS 推送。建议使用注册邮箱先通知故障、修复版验收后再通知恢复，配合已有客服渠道；先以获授权的自有收件箱验证实际收件与链接，不能把入队或 SMTP 接受等同于客户阅读。后续内置本地故障提示及独立恢复入口，避免提示内容本身依赖故障域名；无有效站外联系资料者本次无法保证主动触达。此轮只补充规划证据，未执行客户通知。

追加机制与节点对照：用户询问形成原因、避免方式和为何网站受阻但节点域名可用。本轮同一无代理 Windows 的 node.lumavia.fyi 默认 A 为 143.203.200.5；Schannel 首页请求因 CRYPT_E_REVOCATION_OFFLINE 失败，独立 Python/OpenSSL 固定 IP 且保留证书链/主机名校验后 TLS 1.3 + HTTP404（约0.81秒）通过，证书有效期至2027-01-19。该对照不验证在线吊销状态。edge.lumavia.fyi 默认 HTTPS 返回404；同一 Python 对 taige.us 正确 IP 的 TLS 约0.27秒被重置。未发送节点凭据、未测实际 WebSocket/VLESS 或计量，因此只报告入口可达。

已查阅 GFWatch/USENIX 的 DNS 注入与模式误封研究、GFW Report 的加密代理识别研究、Cloudflare ECH/SNI 文档；机制可解释分层失败，不能反推本域被列入规则的具体触发事件。网站公开、域名历史、规则分类或更新均不能在缺乏证据时写成本次根因。提案补“两服务入口+一静态恢复入口”、独立域/网络/更新通道、双栈和缓存容错及源站故障边界；不把同主域子域、改IP、CDN或加密DNS当成保证解封。未改生产、未购域名、未发布修复客户端；仍为规划。引用与验收边界见[机制和路线矩阵](./.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md#阻断机制与不同故障的备用路线)。本轮笔记及新增链接检查后提交，GitHub回读结果在聊天报告。

追加橙云可行性核验（13:43–13:44，北京时间）：用户询问开橙云能否解封。无代理Windows对taige.us分别--resolve到CF 172.67.132.124/104.21.13.31，TCP约0.21/0.23秒、TLS约0.25/0.30秒重置（curl35）；同172地址对board.taige.us严格TLS/HTTP200。Mac当前代理路径对同两个CF地址上的taige均严格TLS/HTTP200，排除“边缘完全不能服务此主域”的简单解释。随后权威A回读仍155.103.118.155。未更改DNS/代理状态，此为固定IP对照，不是已切橙云的线上验收；结果支持域名相关干扰，不能承诺橙云恢复旧版API/更新。已核对Cloudflare代理状态和ECH官方文档；橙云改变目标网络，ECH另需客户端链路支持。证据已加入现有提案，本轮无应用或生产变更，未发新版。

<!-- client-resilience-plan-20261102:end -->

<!-- taige-access-20261102:start -->
## 2026-11-02：taige.us 国内无代理访问诊断

用户反馈主域名无法访问，要求使用同局域网另一台未开代理的电脑确认是否被墙。先前 Mac 环境有 TUN 与 fake-IP，代理下成功只能证明站点可访问；本次通过既有 SSH 连接 Windows 执行只读对照，未启停软件或修改网络设置。

- Windows：`ProxyEnable=0`，WinHTTP 明确直连，无代理环境变量；仅 WLAN 活跃，目的地址经 WLAN 默认路由到家庭网关，hosts 无 taige 条目。保留的旧 ProxyServer 字符串不等于已启用代理；HTTPS 探针显式使用 `--noproxy '*'`。普通对照网站返回 200。
- DNS：Windows 默认网关及指定阿里/腾讯 DNS 均返回 `93.46.8.90`；Mac 对阿里 DoH 查询取得 `46.82.174.69`，Google/Cloudflare DoH 与权威服务器一致为 `155.103.118.155`。存在明确错误解析，不能当作正常 CDN 调度。
- 主域直连：默认解析访问连接超时。`--resolve taige.us:443:155.103.118.155` 保留正确 Host/SNI/证书校验，TCP 约 0.22 秒建立，随后 TLS 重置，curl 退出 35；强制 TLS 1.2 复测相同。独立 Python/OpenSSL 对相同 IP 的 `taige.us` SNI 收到 WinError 10054（总计约 0.27 秒），而其他/无 SNI 收到服务器 `unrecognized_name` TLS 告警（约 0.42–0.50 秒）。后者是协议对照失败，不能记为正常网站访问成功。
- 结论：DNS 污染已证实；正确 IP 的 TCP 可达，但特定域名 TLS 仍遭重置，高度符合域名/SNI 干扰。未抓包或核对链路中间设备，不能绝对归因某个设备；没有证据表明网站整体宕机或目标 IP 全端口不可达。经代理指定正确 IP 可取得严格 TLS/HTTP 200；改 DNS 或 hosts 不能独自解决本次 Windows 现象。
- 备用入口：`board.taige.us` 仍解析到 Cloudflare；Windows 的首页、`/clients`、`/api/v1/guest/comm/config`、`/theme/Xboard/assets/umi.js` 返回 200，JS 完整 GET 成功。固定 `104.21.13.31`、`172.67.132.124` 及 IPv6 `2606:4700:3032::ac43:847c` 的首页 GET 约 0.89–0.97 秒、严格 TLS 通过；另一解析地址 `2606:4700:3037::6815:d1f` 的固定 IPv6 请求连接超时（6 秒）；默认 curl 连接与 Python TLS 也有超时样本，与该地址不可达现象相符，但未逐次抓包证明因果，保留稳定性缺口。未登录账号、取真实订阅、付款或测试代理节点。

沿用[现有网站入口决定](./.agents/notes/implemented/architecture/2026-10-22-website-flawless-relay.md)，先提供既有备用网址；本次只诊断，不切 DNS、不迁主域或订阅、不改应用。若用户要求恢复主入口，后续须独立核验候选域名/路线的国内 DNS、TLS 与业务入口，再决定切换；不能把换 IP、改 hosts 或同主域子域名当作保证有效的方案。

交付范围为四份诊断文档，本地笔记结构、相对链接与新增锚点检查通过；中文提交至 master，沿用已有纯文档 `[skip ci]` 约定；不触发镜像/客户端构建、GitHub Release 或生产部署，不更新版本号。推送后按该提交 SHA 从 GitHub 回读 README/progress 并在聊天报告核对结果；本节不预写未完成的远端结果。其他任务的暂存及未暂存内容保留。
<!-- taige-access-20261102:end -->

<!-- singbox-template-20261030:start -->
## 2026-10-30：sing-box 默认订阅兼容修复

用户要求复现香港入口完整订阅的旧模板兼容问题，最小修复并保留工作区香港文档，不修改生产。读取未提交香港入口笔记与已提交第一阶段替换笔记后，确认待办属于完整配置格式；单节点代理成功不能覆盖模板验证。

- 数据来源为 SubscribeTemplate 数据库，首次迁移导入仓库文件。适配器声明 1.13 基准，而旧默认仍包含 address DNS、入站 sniff/domain_strategy/endpoint_independent_nat 与特殊出站。使用合成域名和 UUID，经真实 ClientController 导出；旧代码/模板在 1.13.19 check 退出 1（legacy DNS），仅修 DNS 后仍退出 1（legacy inbound fields）。
- 默认模板采用 typed DNS、default_domain_resolver、resolve/sniff/hijack-dns，移除未引用 block DNS/出站；保留解析 IP、直连/代理选择、TUN 地址与严格 TLS 节点参数。降级器补回旧 DNS 引导及直连 detour、入站字段，避免只更新 JSON 破坏旧客户端。不通用改写数据库自定义规则，取舍见[修复笔记](./.agents/notes/implemented/bug-fix/2026-10-30-singbox-template-compat.md)。
- PHP 8.2.33 + SQLite 内存库、禁网容器：SingBoxTemplateTest、ClashMetaTemplateTest、SubscriptionNamesTest 与 Probes 合计 **37 项 / 471 断言通过**，本轮新增 9 项。真实 sing-box **1.9.7、1.10.7、1.11.0、1.12.0、1.13.19** 各通过完整导出 check；未启用 legacy 兼容环境变量，没有实际启动 TUN 或连接香港服务器。
- 扩展 Desktop + Probes 95 项有 **2 失败 / 3 错误**，均为既有 ClientDownloadTest：HEAD 中代码索引 0.1.5 安装包，HEAD manifest 为 0.1.9。未把此下载目录问题混入修复。Website Home Checks 增加路径触发、固定摘要内核安装和独立完整订阅测试步骤，仍保留原全套检查，不掩盖既有失败。
- 香港入口运维文档、未提交架构笔记及原 README/progress-log/能力地图片段保留原归属；既有暂存桌面修订与并行容量看板工作不纳入本轮提交。本地 `python3 .agents/workflow.py verify` 通过（38 篇，含原未提交笔记），工作流 actionlint、diff 和本轮文档链接检查通过。

实现提交 `1005bf718e6bc2b0aadfec68ff45a2013faae5be` 已中文提交并推送 master，README/progress-log 已按该 SHA 从 GitHub 回读逐字节一致。只提交本轮 9 个文件/片段；原香港入口两文件与任务开始时逐字节一致，原 4 文件暂存修订保持。

远端验收：[笔记](https://github.com/nanashiwang/Xboard/actions/runs/41000180430)、[节点探针](https://github.com/nanashiwang/Xboard/actions/runs/41000180483)、[邮件检查](https://github.com/nanashiwang/Xboard/actions/runs/41000180511)均成功。[Website Home Checks](https://github.com/nanashiwang/Xboard/actions/runs/41000180502)固定内核下载/摘要校验和完整订阅专项成功（PHP 8.2.35，9 项 / 236 断言）；全套 Desktop 为 77 项 / 767 断言、2 失败 / 3 错误，与本地下载目录基线问题相同，view:cache 跳过，工作流整体为 failure。

[Docker Build and Publish](https://github.com/nanashiwang/Xboard/actions/runs/41000180490)双架构构建及推送成功，源码 revision 为实现 SHA，镜像 `ghcr.io/nanashiwang/xboard:1005bf7`，摘要 `sha256:9ef2985792ea8e993dd023c2bdae5ac14c290763013878f729c19b2a7405827d`。流水线记录编号 `20261030-1005bf7`；该编号不代表生产页面版本已更新。此交付记录使用 `[skip ci]` 文档提交，不重复构建相同代码。

生产数据库模板、节点与应用服务未操作；既有安装需要另行备份、审阅并更新数据库模板后重新导出验收。Xboard 服务端版本沿用 Docker CI 的日期加提交号；没有服务端 GitHub Release/安装包流程，Capybara 发布流程不适用于本次 PHP 模板修改，因此不创建客户端版本或 Release。
<!-- singbox-template-20261030:end -->

<!-- residential-capacity-20261030:start -->
## 2026-10-30：家宽订阅与出口容量看板

用户要求在管理看板按家宽节点看订阅人数，以判断是否补充套餐；随后确认独享分配与共享授权一起显示并区分。新增管理员只读GET `stat/getResidentialCapacity`和管理首页扩展，复用现行分配模型及占用条件，不改编译管理子模块、套餐、订单或节点状态。统计口径、备选和限制见[决定](./.agents/notes/implemented/feature/2026-10-30-residential-capacity-dashboard.md)。

独享按当前套餐未封禁未到期（含永久）的账号统计，耗尽流量仍有订阅；有效分配与仅订单预留拆分，续费不重复，过期预留不占用，处理中订单继续预留。每IP显示节点名、出口IP、状态、已分配、预留、占用/5、健康主用可分配空位；停售、套餐上限、备用和过期健康限制当前可新增。有占用的停用节点仍显示，无占用退役节点隐藏。共享按当前公开家宽标记、普通套餐及权限组统计，按后端合并别名并去重，同人多个节点不相加；不等同于在线、并发或实际连接授权。

页面每60秒及手动刷新，退出登录/切换账号/离开首页取消请求并移除；请求失败清空旧容量、提供重试；名称转义和管理员鉴权覆盖。共享条目默认展开，表格窄屏独立横向滚动，保留原看板和节点质量扩展。新增`inspect-residential-capacity`运维入口仅核对已部署路由管理员中间件、视图资产SHA与聚合数据，不返回用户身份或凭据。

本地PHP8.2.33相关94项571断言、前端5项通过；首次权限测试发现原StatController初始化Redis，改为独立控制器消除无关连接依赖；夹具补齐必填rate后通过。Playwright合成容量数据验证桌面、390px、深色、刷新失败/重试、路由往返及退出登录，控制台无错误、页面无横向溢出；夹具人数不作为生产人数。两份工作流actionlint及笔记/链接检查通过，统计相关路径已加入现有订单CI。

实现6e077e3a27d5ed971bf531d07d8c5d5e072b5848已提交推送master，README/progress按该SHA从GitHub逐字节回读通过。[订单及前端CI](https://github.com/nanashiwang/Xboard/actions/runs/40999949492)、[笔记](https://github.com/nanashiwang/Xboard/actions/runs/40999949545)、[管理工具](https://github.com/nanashiwang/Xboard/actions/runs/40999949476)、探针/邮件检查均成功。[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/40999949564)构建及推送完成，标签`ghcr.io/nanashiwang/xboard:6e077e3`、manifest摘要`sha256:b735993037ef5740e4a8ab7e0e964c0e9a0e94e715973c3a068f4e91ab4b5fc5`，流水线版本`20261030-6e077e3`。此为构建标识，不是当前线上版本。

生产未部署、未运行线上功能验收。期间并行任务提交1005bf7及记录9ba89fc，该任务明确要求不改生产，且其完整Desktop CI揭示已有下载代码0.1.5与manifest0.1.9不一致。现有管理命令拉取整个master镜像，不能把本次看板等同于授权上线全部并行改动，也不应部署已知会破坏下载目录的整镜像；没有回退他人提交或修改生产以绕过。已向用户提出上线范围选择：修复下载目录后一起部署当前主分支，或先交付本次看板代码。待回复期间保留生产现态。本次后台沿用双架构镜像、日期/提交版本发布方式；无服务端GitHub Release流程，不更新桌面客户端版本或套用其安装包Release。

用户随后明确选择“修复下载页后，一并部署当前主分支”，已授权合并上线范围，前述等待状态结束。下载目录改为从清单中capybara-latest.json的官方发布URL提取版本，五种安装包、版本标签、源码/Release链接一致；历史包保留且不混入当前目录，缺包明确拒绝。复用[下载决定](./.agents/notes/implemented/feature/2026-10-23-capybara-client-downloads.md)，没有发布新的桌面安装包或擅自把更新索引升到其他版本。

修复后Desktop/Dedicated/Operations/Payments/Probes合计173项、1441断言通过，初次仅真实内核检查因未指定二进制跳过；随后挂载已验证的1.13.19内核，SingBoxTemplateTest九项236断言全部通过。前端五项及下载同步回归通过。部署前先走既有sync-downloads验证与同步资产；本轮新增线上检查核对未登录API真实403及HTTP返回静态资产与磁盘SHA一致。当前代码检查完成，构建及部署结果随后记录。
下载修复40fe26b74600f48181a5f54b6abbea73f306817e已推送master并回读README/progress一致。[Website检查](https://github.com/nanashiwang/Xboard/actions/runs/41010210411)恢复成功，笔记/探针/邮件CI通过；[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/41010210450)发布成功，manifest摘要`sha256:6c299d234fd7dd269d77ab31267ef18f2f5d6ee7c42373e1ba897cb79108b569`。[资产同步](https://github.com/nanashiwang/Xboard/actions/runs/41010116135)逐文件大小/SHA及更新索引引用校验通过；[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/41010840562)于北京时间13:54完成，SQLite一致性备份`before-deploy-gmcgyafx.sqlite`完整性通过、Nothing to migrate、容器Healthy且revision匹配40fe26b。流水线编号20261030-40fe26b，应用配置version仍为1.0.0（Dockerfile从固定源码重新克隆，不能将流水线改写值当成运行值）。

[首次线上看板检查](https://github.com/nanashiwang/Xboard/actions/runs/41011079414)确认未登录真实403、静态JS/CSS HTTP与磁盘SHA一致；独享1人、预留0、占用1/5、当时健康可新增4。但共享列表为空，不能判为功能完整。随后[只读库存](https://github.com/nanashiwang/Xboard/actions/runs/41011235106)定位：公共源323/324、后端336/337仍授权普通组1–4，退役固定池15/16的shared_server_id仍引用这些后端；错误排除全部池关联导致漏报。改为只排除真正独享标记，按普通套餐组判断共享，监控组6单独来源不计入；新增启用/退役池复用回归后，相关PHP 95项576断言、前端5项通过。健康探针会变化，此次库存出口14已不健康，不能把前次4个可售名额当固定保证。

线上`https://taige.us/clients`返回200，五种Capybara安装包均为0.1.9，各下载HEAD200且Content-Length匹配清单，公开更新索引SHA及版本一致；桌面/390px浏览器无脚本错误和横向溢出，截图已核对（全页窄屏拼接出现重复绘制，改独立390px上下文视口截图确认页面正常、H1仅一个）。公共看板静态资产SHA也匹配提交。sing-box代码随整分支部署，既有数据库模板没有自动替换，不声称线上完整订阅已升级。共享统计修正版的构建及再部署随后记录。
**最终上线结果：** 共享修正`4b2a71a949c7349db1268293c4dcd58c0bb3a9b9`已推送master，README/progress按该SHA远端回读一致。[订单及前端CI](https://github.com/nanashiwang/Xboard/actions/runs/41011544583)、笔记/探针/邮件检查全部通过；[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/41011544656)发布成功，标签`ghcr.io/nanashiwang/xboard:4b2a71a`，manifest摘要`sha256:cc503e52d17d52b1c8e96dab9c65de9cd7117772344f72ab1da79eceb1fd213d`，构建编号`20261030-4b2a71a`。[再次部署](https://github.com/nanashiwang/Xboard/actions/runs/41012053646)于14:06:55完成：一致性备份`before-deploy-hrey261m.sqlite`完整性通过，Nothing to migrate，容器Healthy，运行revision精确匹配4b2a71a。运行配置version仍为1.0.0，不将其与构建编号混同。

[最终线上检查](https://github.com/nanashiwang/Xboard/actions/runs/41012249146)于14:07:47成功：管理员中间件、未登录真实403、HTTP JS/CSS与磁盘及本地提交SHA一致；公共资产也经真实域名核对。共享后端336/337分别为美国02/01，各6位有效普通套餐用户获授权，对应192.220.24.147/216.36.108.128；两行是同一批用户，不能累加。独享套餐5/出口14（216.36.108.173）有效订阅1、已分配1、未分配0、预留0、占用1/5；验收时健康且可新增4。此前观察过健康波动，数字是该时点快照，页面持续刷新且不会把不健康空位当可售。最终部署后再次浏览公开下载页，HTTP200、五个0.1.9安装器链接正确、无脚本错误/横向溢出。后台交互以合成夹具测试，生产验收覆盖真实聚合、鉴权和资产，不声称使用真实管理员账号完成浏览器交互。

本次完成后台能力、下载页修复及用户批准的整主分支应用部署；不修改分配/套餐/节点权限，未更新既有sing-box数据库模板，也不声称恢复外接线路。后台沿用镜像发布，没有独立GitHub Release或新的桌面安装包。本记录以中文文档提交推送，随后按最终提交SHA回读README/progress；保留工作区其他任务的暂存与未暂存改动。
### 后续反馈：移到左侧独立模块

用户明确要求新增左侧模块、移除原仪表盘位置。沿用“节点质量”的独立页面方式，侧栏增加“家宽订阅与容量”，地址`#/?page=residential-capacity`；独立标题/内容区和选中态，离开恢复原页面，首页不加载容量接口。手机版点击后收起菜单，桌面折叠时保留可访问名称和图标，资源版本升到v2。仅变更入口和展示，统计接口/权限/数据口径不变；[新展示决定](./.agents/notes/implemented/simplification/2026-10-30-residential-capacity-page.md)局部替代原首页卡片决策。

本地前端6项、PHP统计API6项34断言及Blade编译通过。实际固定版本React后台壳加载合成接口数据，Playwright覆盖首页无卡片/无家宽请求、侧栏选中、独立标题、直接刷新、浏览器前进后退、节点质量往返、失败/重试、深色/390px、折叠侧栏及退出清理。桌面/手机截图核对且无脚本错误；修正夹具订单汇总缺字段和srcdoc消息来源后通过，未修改生产统计处理。笔记和链接校验执行；此时尚未将侧栏版本部署，CI、镜像及线上结果随后记录。
侧栏实现`b13859816d96919cf9a880c85c6413072dbd1ea7`已推送master，README/progress按该SHA从GitHub回读一致。[订单及前端检查](https://github.com/nanashiwang/Xboard/actions/runs/41019715691)、[探针检查](https://github.com/nanashiwang/Xboard/actions/runs/41019715806)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/41019715776)全部成功。[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/41019715796)构建与推送成功，标签`ghcr.io/nanashiwang/xboard:b138598`、manifest摘要`sha256:59d916a1ac539dc94789d094df97654d67e7ef5c0203d7e6303e45d5de475cd6`，构建编号`20261030-b138598`。

[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/41020270637)于15:29:22完成：SQLite在线备份`before-deploy-txfdzf9n.sqlite`完整性检查通过、Nothing to migrate、容器Healthy，运行revision精确匹配b138598。[15:30:27线上核对](https://github.com/nanashiwang/Xboard/actions/runs/41020477300)确认管理员中间件、未登录403以及新JS/CSS实际HTTP字节和本地提交SHA一致；另从公开域名获取`?v=2`资产逐字节一致。真实聚合仍为共享两节点各6人授权、独享分配1/5、预留0、验收时健康可新增4。运行配置版本仍1.0.0，与构建编号分开记录。导航交互使用本地实际后台壳加合成数据，生产核对为真实接口/静态资产，不声称使用真实管理员账号完成浏览器操作。

侧栏模块调整已上线，刷新后台即可使用；按既有镜像流程发布，无独立服务端GitHub Release。最终记录以中文文档提交推送master并回读README/progress，不混入其他任务已有暂存及未暂存内容。
<!-- residential-capacity-20261030:end -->

<!-- upstream-disappearance-20261028:start -->
## 2026-10-28：外接节点消失与全量不可用复核

用户反馈“外接节点都没了”。按既有[外接决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)复核 DB、自然保护周期、原始来源和真实公开代理；没有调整信任政策或生产节点。

- [16:25 运行状态](https://github.com/nanashiwang/Xboard/actions/runs/40656731516)：timer active，oneshot Result success/退出0；自然周期时间16:25:28，来源获取成功。41条中撤下31条：来源指纹变化5条（U01/U03/U06/U32/U41）、来源缺失1条（U07）、另12条公钥不符、13条握手超时。独立28条AnyTLS结果为14公钥不符、13超时、1不可达；与来源失败重叠，不能相加为撤下总数。安装四文件SHA与当前代码一致，批准pin摘要保持。
- [节点只读清单](https://github.com/nanashiwang/Xboard/actions/runs/40656730866)确认31对已隐藏/后端停用，剩余U17/U18/U19/U20/U24/U26/U27/U28/U29/U30。四档可见外接为0/0/2/10，分别加6条自建后为6/6/8/16。公开别名的enabled=false属于既有设计，可见性应看show和套餐组，实际后端看enabled，不能据此误报41条全被停用。
- 对照美国替换前[15:18清单](https://github.com/nanashiwang/Xboard/actions/runs/40649142724)，82条外接记录的名称、上下级、分组、show/enabled、机器、标签、倍率、端口和host均一致，当时已只剩这10条。入口服务仍为PID202530、NRestarts0、active/running，仅10个对应回环监听；入口IPv6严格TLS请求Cloudflare返回200。可见性减少不是本次美国出口替换引入。
- [来源及候选观察](https://github.com/nanashiwang/Xboard/actions/runs/40657421537)成功：41条额度/有效期均通过；U07匹配0项，另5条唯一条目的指纹改变。13条旧端点超时线路的当前地址已不在本次来源DNS答案中；有候选返回新公钥，仅U09另有保留原pin的候选。U20/U24旧地址的QUIC公钥也不匹配。面板观察环境缺IPv6，Trojan/部分QUIC不可达不单独作为实际入口结论。私有计划`5ee3eee08f244b63883754aa45f6b1a7`、SHA`560c5fd16804d1c71a72b2249bd481d5a9eaea4f072a47e1f6386b598c328dbe`仅是观察，不是身份批准；production_mutated=false。
- [16:34公开路径实测](https://github.com/nanashiwang/Xboard/actions/runs/40657675975)执行41条、每条Cloudflare/Google双目标：31条已撤下线路全部真实拒绝；剩余10条均失败（3条Trojan超时，7条Hysteria2 HTTPS/TLS失败），本次没有外接线路通过。同期入口日志脱敏统计14条公钥拒绝、7条超时，与配置/观察证据一致。该工作流整体failure是正确结果，不能把31条“拒绝验收通过”说成31条可用；全新内核、严格TLS、无DIRECT，前后配置一致，临时进程和目录均清理。

复用部署preflight的[尝试](https://github.com/nanashiwang/Xboard/actions/runs/40657310928)在database_state_drift停止：该阶段绑定部署时完整状态，当前撤下状态已变化，不适合作为此时健康检查。没有写入，改用现态status、prepare和允许既有撤下范围的public-check。上述诊断运行没有重启入口、改变DB/pin/来源、恢复节点或部署应用；prepare仅在私有维护目录保存观察计划。

结论：旧固定IP/公钥与上游当前状态脱节，运行时保护撤下31条；既有守护只检查AnyTLS，未覆盖仍公开的3条Trojan及7条Hysteria2，当前可见不等于可用。恢复需重新核对5条来源变更和1条缺失，验证现有来源的地址/证书候选，再按隐藏应用、真实公开路径验收、发布、pin同步流程处理；单次握手观察不自动批准新公钥，也不以关闭TLS校验作为恢复。后续是否将保护覆盖全部协议属于单独行为改动，本轮未实施。

本轮仅更新README、能力地图、既有笔记和本记录；文档链接、diff与`python3 .agents/workflow.py verify`通过后以中文文档提交推送master，并按提交SHA回读README/progress。无应用或客户端版本变化、无镜像构建/生产部署或GitHub Release；不创建空版本。
<!-- upstream-disappearance-20261028:end -->

<!-- us-retirement-20261028:start -->
## 2026-10-28：美国出口退租与替换

用户指定216.36.108.128、192.220.24.147替换四档普通套餐原美国出口，216.36.108.173为独享唯一美国出口，其余不续费。[决定](./.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)保留原协议、2×倍率、监控组6与五名额分配规则。

- 线上只读检查[40649142724](https://github.com/nanashiwang/Xboard/actions/runs/40649142724)确认三个目标已接入，旧固定池11个启用出口、1个既有绑定位于出口17、无处理中订单。预检[40650776322](https://github.com/nanashiwang/Xboard/actions/runs/40650776322)的三个目标及香港备用共四条线路，Cloudflare/Google双目标和出口IP全部通过。
- 北京时间15:34完成一致性SQLite备份（integrity_check=ok），事务将既有绑定迁至出口14；普通源#324/#323沿用美国01/02，分别对应后端#337/#336；固定源#322、后端#335、别名#348继续美国10，唯一启用池项#14。其余10个美国出口撤销权限、隐藏公开源/固定别名并停用后端。容量15→5，香港与其他国家/第三方配置保持。旧WireGuard/Nginx和数据库记录保留，不销毁服务器。
- [应用40650912219](https://github.com/nanashiwang/Xboard/actions/runs/40650912219)完成迁移及37项真实代理/拒绝，随后验收脚本引用只有PHPDoc而未实现的User.subscribe_url属性失败；改用Helper::getSubscribeUrl。后续[40651967026](https://github.com/nanashiwang/Xboard/actions/runs/40651967026)同37项再次通过，但实际订阅启用[vless]前缀及提示行，精确名称比较失败；解析器已按实际输出修正并新增两项回归，不改变客户订阅格式。
- 原NAS健康判定有间歇超时，两次临时固定账号分配失败；[40653528720](https://github.com/nanashiwang/Xboard/actions/runs/40653528720)五分钟只读等待未恢复，正确失败，未放宽阈值或手动改healthy/checked_at。[状态对照40654304195](https://github.com/nanashiwang/Xboard/actions/runs/40654304195)确认配置正确，30个既有账号、5个套餐、55笔订单静态字段无意外变化。用户提供NAS登录信息后只读核实设备和探针，凭据不落盘；日志显示三个目标已有成功HTTPS及256KiB上传/下载，也有面板上报/其他线路超时。通过原探针模块从NAS对#322做三次独立真实轻量检测，16:13:47、16:15:06、16:16:23均Google/Cloudflare成功、出口216.36.108.173，经原接口上报。没有改NAS服务、路由、配置、监控阈值或健康判断；临时测量目录已清理。
- **最终完整验收[40655295874](https://github.com/nanashiwang/Xboard/actions/runs/40655295874)成功**：四档普通加独享共5项实际HTTPS Sing-box订阅逐项匹配数据库、无重名；当时总路线数6/6/8/16/2，其中普通四档固定6条自建，独享为美国10和香港01。第三方现有动态撤下状态未由本轮修改，不能沿用历史14/22/34/47宣称当前总数。37项真实代理/拒绝全部通过，包含两新公共出口、独享目标、香港备用、十个退役出口和跨套餐隔离。删除5个QA账号后跨同步周期，9项旧QA身份真实请求全部拒绝；历次临时身份、绑定及迟到统计清理。最终出口14健康、占用1/5、仅一个美国池项；30账号/5套餐/55订单再次对照无意外改变。
- 自建NAS探针从17条收敛为7条，入口采集从16隧道收敛为7条；三个保留隧道的WireGuard端点与指定公网IP逐项匹配。入口先备份再仅重启采集器，七peer连续上报成功，Nginx/WireGuard保持active。此操作不代表长期运营商网络稳定，只有一个固定美国出口也意味着没有美国固定故障备用，香港备用保持。

本地PHP8.2.33容器Dedicated/Payments **67项、412断言**通过；迁移新增四项覆盖预留保留、权限隔离、超容量/过期健康/备份失败拒绝，Python两项覆盖真实订阅前缀及多余/重复路线。PHP组合语法、Python编译、Actions语法、JSON映射、笔记门禁与文档链接通过；最终远端工作流复跑四项PHP与两项Python成功。生产备份位于宿主`/root/Xboard/backups/us-retirement-20261028/before-w_b3m_68.sqlite`、容器`storage/app/backups/us-retirement-20261028/`和入口`/root/xboard-us-retirement-20261028/`。回退须先核对新订单/绑定再恢复本次字段，禁止整库覆盖。

工具提交23a33c3及后续修正均按中文提交推送master；最终当前映射、能力地图、运维及决定随交付提交，README/progress-log按该SHA从GitHub回读。既有未提交香港/桌面改动保持原归属。没有应用/客户端源码或版本更新，没有应用镜像构建/部署或GitHub Release；仅运行配置迁移和验收。服务商自动续费开关未操作，节点停用不等于取消账单或销毁服务器。
<!-- us-retirement-20261028:end -->

本文件保存项目反馈、排查结论、方案取舍、后续行动及验证结果。当前摘要见 [README.md](./README.md)，代码索引见[能力地图](./docs/FEATURE_MAP.md)，详细取舍链接到[决策笔记说明](./docs/AGENT_NOTES.md)中的统一笔记树。记录日期使用 Asia/Shanghai。

每次完成后先回读本地文档，再在推送后按提交版本从 GitHub 回读 README.md 与 progress-log.md。未运行的检查、未完成的构建、未发布的版本和未部署的代码须明确区分；不记录密钥或用户凭据。


## 2026-10-27：办公网域名自动直连

用户反馈 Windows 办公网站在客户端运行时 ERR_CONNECTION_CLOSED，退出后恢复，v2rayN 的 PAC 和系统代理均正常；用户拒绝手动设置电脑代理例外作为使用步骤。独立 DNS 查询显示反馈域名返回内网地址，公开记录仅保存通用机制，不记录企业域名、IP、路径或参数。默认订阅的私网规则含 no-resolve，域名可在后续 GEOIP 才被解析，最终错误落到代理；固定内核隔离对照复现该问题。用户所述直连也失败尚无现场日志，不能断言全部模式具有同一根因。

0.1.11由客户端加入可解析域名的内网直连规则；规则模式自定义规则优先，全局使用内网DIRECT加MATCH,GLOBAL，对外仍展示全局模式/节点；配置确认同时核对规则数量和代理契约，回退和模式间节点保留继续生效。直连DNS缺省使用system，保留显式设置及公网策略；纯企业DNS域名可能需要显式直连规则。无需用户修改Windows代理设置，没有硬编码反馈域名。取舍、历史审计和边界见[内网决定](./.agents/notes/implemented/bug-fix/2026-10-27-capybara-private-network-routing.md)。

本地前端75项、脚本16项、Rust59项通过（另1项既有手动钥匙串测试忽略），TypeScript/Vite及cargo fmt通过。新增固定Mihomo合成UDP DNS、HTTP服务与代理夹具，验证三模式的域名HTTP/CONNECT字节通道，公网全局请求实际到达所选代理、原有自定义优先级/模式选择/写盘失败回退，以及缺省system解析和显式DNS保留。首轮新测试错误假设代理只重试一次，观测10次后改为校验实际代理命中且内网不新增命中，未弱化出口验证。测试不改系统代理/DNS，不代表Windows公司内网或TLS证书业务验收。

实现提交 `34db7fcb062f0ba12b636089a5797343951d3832` 已推送master，README/progress已按该SHA从GitHub回读一致。[四目标构建40479066479](https://github.com/nanashiwang/Xboard/actions/runs/40479066479)全部成功，含Windows/Linux/macOS两目标的原生测试和安装包；笔记CI通过。push工作流的publish按既有配置跳过，复用同一提交四目标附件与现有更新脚本发布[0.1.11正式Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.11)。

发布验收：18附件全部uploaded，GitHub大小与SHA-256逐项匹配本地已验文件；四份目标摘要、总摘要、四目标签名、中文说明及更新索引通过，源码包104文件逐字节匹配实现提交。标签/target/Latest均已确认。签名/摘要附件上传出现间歇连接超时，每次先回读确认已上传内容，再仅补传缺失附件；完成18附件全量验收后才公开Release。官网/应用内更新源未同步，服务器与生产节点未修改。Windows公司网络仍需用户安装新版、断开重连并重新打开原网页复测，无需手工修改系统配置。

## 2026-10-27：切换分流模式保留节点

用户反馈切换规则时此前选中的节点不需要变化。定位为规则选择器和GLOBAL分别记忆节点，reload保留各自旧值。0.1.10模式切换从原生内核读当前选择：规则带入GLOBAL，从全局离开带回首页当前规则组，直连不清空；其他组保持。前端只传规则组提示，旧global_target仍由原生覆盖。配置首刻写入选择并回读确认，保存失败恢复切换前模式和各组选择快照。取舍及边界见[决定](./.agents/notes/implemented/bug-fix/2026-10-27-capybara-mode-selection.md)。

本地前端75项、发布/网页脚本16项、Rust57项通过，1项既有手动钥匙串测试忽略；TypeScript/Vite构建通过。真实内置Mihomo隔离回归覆盖规则/全局双向、两种直连往返、多组隔离、订阅刷新、磁盘保存失败的实际内核/磁盘/界面状态回退；自动组解析、循环引用、目标不兼容及前端组提示另有回归。测试没有修改本机系统代理，不代表Windows实机网络验收。版本已同步0.1.10。

实现提交 `8fb63ecbcf599e6cac8d818ba4f128c21a0fa0e0` 已推送master，README/progress按该SHA从GitHub回读一致。[四目标构建40471554545](https://github.com/nanashiwang/Xboard/actions/runs/40471554545)全部success：Windows原生62项、Linux56项、macOS两个目标各57项通过；笔记CI通过。push工作流的publish按既有配置跳过，随后复用同一提交的四目标Actions附件与现有发布脚本，用现有账号发布[0.1.10正式Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.10)，没有重复构建或更改工作流权限。

发布验收：18附件全部uploaded，GitHub大小/SHA-256逐项与已验文件相同；五份摘要清单、四目标签名、中文说明与更新索引通过，源码包104文件逐字节匹配8fb63ec。标签与target精确指向实现提交，正式版和Latest已确认。Intel附件下载曾遇EOF/TLS超时，重新下载并核对GitHub artifact摘要；Linux AppImage首次上传在查询Release时超时，确认其余17附件后仅补传缺包，完成校验后才公开。官网/应用内更新源未同步，服务器应用和生产节点未修改；Windows实机升级与业务网络仍待用户使用验证。

## 2026-10-27：Windows 本机调用502修复

用户在0.1.8交付后报告两次 `502 Bad Gateway: Unknown error`，URL为本机15721的/v1/responses。用户随后回复“Windows，已更新并重连”，确认502发生于Windows安装0.1.8并断开重连之后；尚未反馈0.1.9使用结果。排查沿用源码与隔离验证，不将本机Mac日志代作用户现场。只读审查YuanHeng源码：正常转发失败含Provider/model/cause，即使上游空502也富化；旧v0.1.74/v0.1.101亦有该路径，不能只因Core旧版本解释裸错误。

Capybara未设置ProxyOverride。单地址修复后，Codex自身也能识别代理，若缺显式本机旁路，http://127.0.0.1:15721可能先进入Mihomo；全局模式不使用订阅的127/8 DIRECT规则。hyper-util0.1.20精确版本矩阵：空列表、<local>、127.*不能旁路本机IP；显式localhost/127.0.0.1/::1能旁路三个本机地址，chatgpt.com仍代理。内置Mihomo隔离复现只使用本机HTTP服务与不可达本机代理：直连200、全局代理空502、规则DIRECT回200。进程和临时配置已清理，没有真实模型调用或系统代理修改。该链路与用户错误吻合，当前用户实际例外/环境代理仍未读取。

0.1.9在既有系统代理流程内合并回环例外，保留旧列表；快照增加原例外字节/类型，旧journal缺键不代表原值不存在，恢复跳过旧版未拥有字段；新journal原值null才表示原字段缺失。仅在当前例外仍等于本次写入值时恢复，用户后来改动的值保留。沿用[Windows兼容笔记](./.agents/notes/implemented/bug-fix/2026-10-27-capybara-windows-proxy-compat.md)，不改DNS、节点、YuanHeng仓库或全局环境变量。

本地前端74项、脚本16项、Rust56项通过（1项既有手动钥匙串测试忽略），TypeScript/Vite构建、cargo fmt和33篇笔记校验通过；新增3项跨平台回归，Windows隔离注册表6项已通过。真实故障电脑仍需安装后验证，不能把隔离复现等同现场恢复。

首轮[40448484810](https://github.com/nanashiwang/Xboard/actions/runs/40448484810)的Windows原生检查在编译测试时失败：`RegType`非Copy，测试转换类型后仍引用原对象导致E0382，尚未执行Windows测试；仅克隆枚举后转换修正，生产逻辑未改。5项本机代理回归与格式检查通过，后续使用修正提交重新执行四目标构建，首轮不完整产物未用于发布。

实现提交 `2707f62` 与测试修正 `66c589c05ccd35928b5cc29cc31ef64a789b6a87` 已推送master，两个提交的README/progress均按SHA从GitHub回读一致。修正后的[四目标构建40448955955](https://github.com/nanashiwang/Xboard/actions/runs/40448955955)全部success，Windows原生61项通过，含6项独立HKCU恢复测试；笔记CI和双架构镜像构建通过。Linux原生55项通过；Linux整项构建18分30秒，其中依赖安装15分02秒，最终全部成功，未跳过平台。

复用同一66c589c提交的Actions附件发布[0.1.9](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.9)，固定源码包、中文说明、各目标与总摘要、4目标签名及18附件GitHub大小/SHA-256全部核验，正式Release、Latest和标签指向亦确认。下载清单新增11个版本文件并最后替换更新索引，旧版本及其他客户端条目保留；4项下载同步回归及实际索引引用校验通过。分发提交 `37a3c4890a79db913d779d260e7735bd4f4e4617` 已推送master，README/progress按该SHA远程回读一致；[静态同步40451987874](https://github.com/nanashiwang/Xboard/actions/runs/40451987874)已success，版本附件校验后最后替换更新索引。公网验收：taige.us的12文件完整下载并核对大小/SHA-256，4目标更新签名通过；taige.us与board.taige.us索引字节一致且版本0.1.9，两域五安装包共10次Range均206、长度与前1024字节一致。用户可通过应用内检查更新或固定版本下载链接获取0.1.9；故障电脑的真实Codex请求仍待复验。没有部署PHP应用或更改节点。

恢复提示：升级后连接卡皮巴拉，再保存工作并完整退出重开Codex应用/CLI会话。reqwest在构建HTTP客户端时读取代理匹配器，Windows设置通知不保证既有客户端重读；YuanHeng自身定期刷新仅覆盖元衡到上游的另一段链路。未读取故障电脑Codex具体版本/环境变量，完整重启属于避免旧配置缓存的恢复步骤，不能保证已经现场恢复。

## 2026-10-27：Windows 原生应用代理兼容修复

用户给出 YuanHeng Switch 本地15721端口的504：OpenAI Official / gpt-6-astra /responses，上游连接超时、os=10060；确认Windows同一节点v2rayN正常，卡皮巴拉全局和规则都失败，浏览器访问正常。用户当前实际客户端版本与进程出站未读取，不能宣称现场修复已验收。

代码定位：Capybara写入 `http=127.0.0.1:端口;https=...;socks=...`，YuanHeng Cargo.lock锁定reqwest0.12.28/hyper-util0.1.20；Windows matcher将整个ProxyServer原样作为一个URI，未解析分协议列表。隔离临时Rust工程用精确依赖测试目标 `https://chatgpt.com/backend-api/codex/responses`：旧列表intercepted=false，单地址和带http协议地址均true。该缺陷发生在Mihomo之前，能解释浏览器正常而切换模式无效；错误中的DNS建议是连接失败的通用提示，不是DNS检测结论。YuanHeng已有每秒代理刷新，无需杀Core；端口动态分配，不建议硬编码7890。

0.1.8使用统一地址，恢复同时严格识别新地址/旧完整列表及本次端口，逐字节恢复原快照；外部改动的代理不覆盖。测试用独立临时注册表子键，不修改真实Internet Settings；不改生产节点、DNS或YuanHeng仓库。沿用[桌面架构](./.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)及[Windows诊断](./.agents/notes/implemented/process/2026-10-26-capybara-windows-diagnostics.md)边界，取舍见[修复决定](./.agents/notes/implemented/bug-fix/2026-10-27-capybara-windows-proxy-compat.md)。

本地验证：前端74、网页/发布脚本16、Rust53通过/0失败/1既有手动钥匙串测试忽略；TypeScript/Vite构建、cargo fmt和33篇笔记检查通过。真实matcher回归覆盖HTTP/HTTPS，所有权回归覆盖新旧格式与第三方端点。[四目标构建40439832271](https://github.com/nanashiwang/Xboard/actions/runs/40439832271)全部success；Windows54项原生测试通过，包括2项临时注册表恢复回归。笔记CI与双架构镜像构建通过，但没有部署PHP应用。

实现提交 `c55963154a08aab7d4bbc2020ecee653e8b95034` 已推送master，README/progress按SHA从GitHub回读一致。此前0.1.7的Actions创建Release返回403，后由并行发布任务补发；本次直接复用成功push构建附件，以现有账户发布[0.1.8](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.8)。上传过程中原HTTP连接持续缓慢，保留草稿中已验证附件并改独立连接补传；未覆盖已有正确附件。正式发布前18附件全部uploaded，大小/SHA-256与本地逐项一致；4平台更新签名、分目标摘要、总摘要、中文说明和固定c559631源码包核验通过，不把草稿上传当发布成功。

新增12个0.1.8静态分发条目，保留其他版本及客户端，更新索引放最后；沿用sync-downloads，仅同步应用安装包/更新源，不部署PHP下载页或改节点。4项下载同步回归和实际新索引引用校验通过。分发提交 `363c1d2` 已推送master并按SHA回读README/progress；[sync-downloads 40443179343](https://github.com/nanashiwang/Xboard/actions/runs/40443179343)成功。公网验收完成：taige.us的12个新版本文件完整下载并核对大小/SHA-256，4目标更新签名通过；taige.us与board.taige.us索引逐字节一致且版本0.1.8，两域五安装包共10次Range均206并与完整包前1024字节一致。应用内检查更新已可获取0.1.8，官网下载页的PHP应用未重新部署。用户随后确认Windows升级0.1.8并断开重连后仍报502；后续回环缺陷与0.1.9发布见上节，故障电脑业务尚未确认恢复。

## 2026-10-27：卡皮巴拉点击节点即连接

用户先反馈Windows选全局后ping0.cc仍显示原IP，随后确认点“一键连接”就正常，之前忘记开启连接；此次不再继续假设代理例外或节点故障，也未更改Windows代理配置/诊断脚本。用户明确要求点击右侧节点即连接与切换，连接按钮自动跟随。

0.1.7新增原生 `select_and_connect`：未连接先同步资格与最新订阅，再验证/选择目标并启用系统代理；已连接只选择，不重复账号请求、代理启用或外网探测。复用GLOBAL持久化和失败回滚，目标消失/选择失败不会连旧节点。前端共用即时操作锁，失败回读真实连接与节点；旧snapshot不会覆盖操作结果。断开后可点当前节点重连，自动加载/测速/模式选择仍不自动连接。决定见[节点即连接](./.agents/notes/implemented/feature/2026-10-27-capybara-select-connect.md)，与已有节点、分流及桌面架构互链。

本地检查：前端74项（新增8项完整App回归）、网页/发布脚本16项全部通过；TypeScript/Vite构建通过；Rust51通过/0失败/1既有手动钥匙串测试忽略（新增6项回归），cargo fmt通过。测试代理操作采用注入，不改本机系统代理。浏览器模拟确认未连接点新/当前节点接通、断开保留选择、全局模式已连接切换和处理中禁用；模拟界面不是Windows实际网络验收。生产节点和服务器应用未更改。

实现提交 `ae21fa943ed60416db7febcdf905fd5b7383f476` 已推送master，README/progress按该SHA从GitHub回读一致。[构建40437927940](https://github.com/nanashiwang/Xboard/actions/runs/40437927940)四目标全部success，publish在创建Release时返回GitHub API 403；没有改权限或重建，取回该run四目标全部artifact，经同SHA发布脚本、说明与公钥核验后用现有账号完成[0.1.7正式Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.7)。

Release的tag/target均精确对应ae21fa9，18附件全部uploaded，GitHub大小/SHA-256逐项与Actions取回的完整文件一致；5份摘要清单、四目标签名、更新索引/中文说明及104个源码文件逐字节比对通过。核验方式为Actions全量附件本地校验+GitHub上传摘要对照，未重复下载同样18个发布文件。并行0.1.8提交未混入本包，未将GitHub latest指针回退。分发提交 `d4e542d1a1077244d737a9528a6d36c895d18010` 已推送master，两个记录文件按SHA远程回读一致。[静态同步40441236431](https://github.com/nanashiwang/Xboard/actions/runs/40441236431)成功，head/operation/18项清单顺序均从日志核对，12个卡皮巴拉文件完成且索引最后替换。随后公开验证23/23通过：主域12文件完整大小/SHA-256、主备域索引与已验Release逐字节一致、两域五安装包Range均通过。应用内更新源为0.1.7；服务器应用镜像与官网页面未部署，原版本下载链接继续保留。下载同步4项回归通过。Windows用户实际升级和新交互仍待现场验证，不能把CI和模拟预览写成实机使用验收。

## 2026-10-27：Actions 部署与维护失败复核

用户反馈“Xboard自动部署和维护工作流连续失败”。按nanashiwang/Xboard的运行事件、OPERATION、失败日志及后续成功执行交叉核对：近期运维红灯均为workflow_dispatch，并非push后反复自动部署。历史失败保留，不通过重跑写操作、忽略退出码或放宽身份校验消除通知。

| 失败原因 | 已有修复与结果 |
| --- | --- |
| 容器及宿主私有manifest缺失 | 49ed292改为宿主持久清单经stdin传递；aadc2b7增加限定范围审计/恢复，[恢复](https://github.com/nanashiwang/Xboard/actions/runs/40386216148)和[prepare](https://github.com/nanashiwang/Xboard/actions/runs/40386468393)成功 |
| 探针配置权限假设过严 | 8462ca6接受root持有0640且组匹配固定服务的原配置，[公开配置缓存](https://github.com/nanashiwang/Xboard/actions/runs/40394547247)成功 |
| 误拒绝省略tls.insecure及聚合输入流被提前消费 | b5f7704按严格false默认语义兼容；5401a8e先校验stdin再初始化后端，[账本创建](https://github.com/nanashiwang/Xboard/actions/runs/40403148046)成功 |
| 旧保护器storage/app缺失 | e3215db按实际storage身份和普通权限建立受限目录，[恢复](https://github.com/nanashiwang/Xboard/actions/runs/40402207185)成功 |
| 运行时预检发现真实上游故障 | [失败预检](https://github.com/nanashiwang/Xboard/actions/runs/40432164490)报告U08超时、U32不可达和U06/U07/U32/U41来源变化；b6fcd6d保留独立复核门，[部署](https://github.com/nanashiwang/Xboard/actions/runs/40432318909)已成功启用撤下保护，不代表批准新身份 |

本次补充三条运维工作流run-name，显示具体operation与分支；上游专项CI的push/PR路径增加维护、运行时部署工作流文件，避免仅修改流程时漏跑回归。沿用[已有决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md#actions-结果与回归入口)，保持权限、并发组、手动触发和退出码行为。

现场复查：[运行时status](https://github.com/nanashiwang/Xboard/actions/runs/40437883265)于10:21成功，phase deployed、服务Result success/退出0、timer active，读取的自然周期时间为10:20:28；28项身份检查完整，仍为原5条异常，无新增撤下，批准pin与安装文件摘要保持。[维护inspect-environment](https://github.com/nanashiwang/Xboard/actions/runs/40438067651)于10:23成功，确认0640/服务组兼容、探针active/running、保护器定时器正常，files/network/policy_mutated均false。较早排队的维护检查40437888029被同并发组后续检查替代取消，未执行远程步骤；本次改为待前项结束后单独运行并成功，取消不记作业务故障。[生产inspect](https://github.com/nanashiwang/Xboard/actions/runs/40437892894)于10:21成功，既有xboard容器Up 16 hours；此操作不证明部署了最新源码。[公开路径验收](https://github.com/nanashiwang/Xboard/actions/runs/40438192536)于10:24:50通过：36条可用线路双目标成功，5条撤下线路实际拒绝，41项验收全部通过、node_configuration_mutated=false。

本地340项上游Python回归全部通过，四个改动工作流actionlint及diff检查通过；本地32篇笔记结构/链接检查通过（含保留的无关未提交笔记）；仅暂存本次文件与文档段落。源码`4f3379dd002bb5d1245ee8767a96cc01bd5dde4a`已推送master，README/progress按该SHA从GitHub回读一致；509个已提交文档文件/目录链接与2个新锚点通过。[上游专项CI](https://github.com/nanashiwang/Xboard/actions/runs/40438654131)、[服务器管理检查](https://github.com/nanashiwang/Xboard/actions/runs/40438654111)、[笔记CI](https://github.com/nanashiwang/Xboard/actions/runs/40438654116)、[双架构镜像构建发布](https://github.com/nanashiwang/Xboard/actions/runs/40438654233)均完成成功；镜像发布不等于生产部署。[更新后status](https://github.com/nanashiwang/Xboard/actions/runs/40438834873)成功，运行标题确认为`Upstream Runtime Guard Deployment · status · master`。本机GitHub API曾间歇TLS超时，重试后回读完成，不计作Actions执行失败。交付记录用独立`[skip ci]`文档提交保存，并再次按提交SHA回读两份文件。此次仅修改流程标识、回归触发范围及文档，不修改应用或客户端版本、不创建GitHub Release、不重新部署应用或改写生产身份；5条异常线路恢复仍需独立证据和复验。

## 2026-10-27：新版运行时保护器部署

用户在41条恢复后明确要求部署新版。核对实际入口具备IPv6、原转发服务PID202530/NRestarts0；面板无IPv6。复用既有guard、公钥批准映射、PHP受限事务，增加证书采集专用SSH worker：入口独立非root用户，root拥有代码和唯一authorized_keys，来源地址限制、forced command、禁止转发，40秒外层期限；只接收已批准AnyTLS的IP/端口/SNI/pin，不传订阅/代理密码，不保存身份，不回传观察公钥。面板响应核对nonce、请求摘要、时间、完整ID/数量及原因，通讯失败不回落本机或DIRECT。

只读预检必须完成28条真实身份与新加坡U04合成错误pin拒绝；测试pin仅在内存中使用。部署备份原代码/服务配置，停止timer并等旧oneshot结束，原子替换限定文件，覆盖ExecStart及180秒期限，立即检查后恢复原timer；回退只恢复本次代码/override，不回滚DB/pin，不重新公开已撤下线路。本地337项Python回归（含14项入口传输/部署回退测试）、工作流actionlint和31篇笔记校验通过。此为实现时检查，生产前置、启用和自然执行结果见本节后文；应用容器、客户端Release和并行香港入口不变。相关[决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)与[运维](./docs/zh-CN/installation/upstream-extension.md#运行时保护器部署与回退)。

源码`053f1fd`已推送并按SHA回读README/progress；[专项CI](https://github.com/nanashiwang/Xboard/actions/runs/40422201616)全337项Python、PHP事务及Go race通过。[生产准备](https://github.com/nanashiwang/Xboard/actions/runs/40422207757)完成原代码备份/专用公钥生成，未替换guard、未改DB；入口worker已按固定摘要安装，非root UID997/GID982、强制命令/源地址/禁转发有效，临时目录已清理、转发服务未改。两次真实预检[第一次](https://github.com/nanashiwang/Xboard/actions/runs/40422483526)、[复核](https://github.com/nanashiwang/Xboard/actions/runs/40422730066)均26/28通过，U08日本05超时、U32卢森堡01连接不可达；不是新pin变化，仍未启用新版。

补上显式expected_failures部署输入：只接受已复核的有限key→原因，要求来源仍批准且内存错误pin实测拒绝；真实失败只能是该集合内同原因，检测执行/映射异常仍拒绝部署。它只允许启用保护器按原规则撤下故障线路，不认可失败身份、不改变pin、不重新公开。新增部署专属只读公开验收，复用原41条公开缓存与核验过的内核；分别验证可用路线和已撤下路线的真实拒绝，不延长或复用旧维护批准期限。

[部署尝试](https://github.com/nanashiwang/Xboard/actions/runs/40431023560)及[再预检](https://github.com/nanashiwang/Xboard/actions/runs/40431297261)均在来源门停止，未替换保护器或重启服务。[只读状态](https://github.com/nanashiwang/Xboard/actions/runs/40431796061)确认仍为prepared、旧timer active/Result success、批准pin SHA保持；旧状态列出U06/U07/U32/U41的source_changed_requires_acceptance。补充脱敏metadata_checks和独立expected_metadata_failures：仅允许显式列出的来源指纹变化启用撤下保护，不把来源变化判通过，不接受额度/有效期等其他失败，也不能覆盖同节点的运行时失败。两类结果分别核对，任何未复核项仍停止部署。新增无写入/无身份变更、原因/范围漂移与双重失败回归；当前尚未启用。

源码`b6fcd6d`已推送master，README/progress按SHA回读一致；本地340项Python回归、actionlint、31篇笔记和525个文档相对文件链接通过。[专项CI](https://github.com/nanashiwang/Xboard/actions/runs/40432164366)成功，包含340项Python、PHP受限事务及Go race。[最新预检](https://github.com/nanashiwang/Xboard/actions/runs/40432164490)输出同组两项身份故障与四项来源变化，新加坡U04错误pin实测拒绝。

[部署](https://github.com/nanashiwang/Xboard/actions/runs/40432318909)成功：北京时间09:24首次运行完成，phase deployed、service Result success/ExecMainStatus 0、timer active，四个安装文件摘要与master一致，批准pin摘要保持。首次新增撤下U08，既有U06/U07/U32/U41继续关闭；没有修改批准来源/pin、地址或应用容器。入口worker复查UID997、强制命令/来源限制/禁止转发与代码摘要通过，原转发服务active/running、PID202530、NRestarts0。代码回退备份保留在`/root/xboard-runtime-guard-deploy/20261027`；回退不恢复已撤下线路。

[公开路径验收](https://github.com/nanashiwang/Xboard/actions/runs/40432554056)于09:27:06完成：36条可用线路双HTTPS全通过（72次，含U04/U05新加坡），5条撤下线路U06/U07/U08/U32/U41各两个目标均实际拒绝；总41项验收通过代表36可用+5拒绝，不代表41条全恢复。全新隔离内核、严格TLS、无DIRECT；所有临时进程/目录清理，前后完整状态与公开配置核对一致。U08日本05固定地址超时、U32卢森堡01连接不可达；U06日本03/U07日本04/U32/U41韩国02来源指纹变化仍待独立人工恢复。[自然执行回读](https://github.com/nanashiwang/Xboard/actions/runs/40432885479)确认09:29:22完成下一轮（距首次303秒，期间未人工启动服务）：service Result success/退出0、timer active，28项身份完整、原5条故障保持、无新增撤下，安装摘要与批准pin保持。340项Python、PHP事务及Go race已通过，最终文档另校验31篇笔记、507个已暂存文档相对文件链接与4个更新锚点，推送后按SHA回读README/progress。本次不新增客户端版本或Release，已发布客户端保持[0.1.6](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.6)；代码和部署记录只提交本轮文件，保留并行香港入口改动。

## 2026-10-27：生产外接线路人工恢复

用户明确希望线路实际恢复，进一步授权“修复已核实的生产公钥和地址，逐条验证并保留回退”，替代此前本轮不改生产配置的限制。沿用[第三方线路决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)，不自动接纳新公钥、不关闭TLS、不更改用户权限/倍率/原自建线路。

恢复前入口执行41条生产原参数、严格TLS/旧pin、全新隔离sing-box的双目标HTTPS基线：2条Trojan成功；22条公钥拒绝（AnyTLS15+Hysteria2 7），12条TCP超时、1条连接拒绝、1条网络不可达，3条CA VLESS系统DNS失败。域名线路另行复验以排除隔离配置缺resolver误报。入口服务active/running、PID202530与重启计数0保持，临时进程/目录清理；此阶段未改生产。源订阅重新HTTPS取回46个条目，41条实际线路。历史两份审计JSON通过唯一index显式关联41个来源名，当前来源均唯一且协议/凭据/SNI/端口/transport匹配；仍用面板approved.private精确核对，不能凭相似名称或共用密码猜对应关系。

补充只读候选[prepare.py](./.docker/upstream/prepare.py)、[数据库快照](./.docker/upstream/snapshot.php)与[限定工作流](./.github/workflows/upstream-maintenance.yml)：机器21及41对映射/父子/标签白名单，来源名SHA与原指纹、额度/有效期核对；28 AnyTLS及3 Trojan枚举源DNS候选并握手采集SPKI，只输出摘要承诺和固定分类，不发代理密码或应用字节、不写生产。私有计划仅保存在面板0700目录/0600文件，候选不是已批准身份；后续必须按固定digest人工审核，并保留字段快照和回退。Hysteria2另需QUIC身份采集，3条CA线路保留公共CA验证。37项Python回归、PHP语法及流程检查结果随本轮提交核验；线上候选准备、更新、恢复公开和实际客户端路径尚待执行，不能写成已恢复。

只读工具提交 `76081a3` 已推送master且README/progress按SHA回读一致；[专项CI](https://github.com/nanashiwang/Xboard/actions/runs/40377030092)37项通过。首轮[准备执行](https://github.com/nanashiwang/Xboard/actions/runs/40377026811)在前置ContractError停止，未写生产；补充固定阶段白名单以定位错误，不输出异常原文、路径或凭据。同步补来源内容摘要交叉核对及多播/保留地址拒绝，38项本地Python回归与PHP语法通过；第二轮准备仍在`database_snapshot_manifest`停止；第三轮安全诊断确认容器私有manifest不存在。读取改为固定宿主私有manifest，经stdin捕获/传入，仍严格核对41对映射，不自动生成缺失映射。宿主文件及完整候选仍待线上核验。

补齐7条Hysteria2的QUIC纯证书观察与3条VLESS公共CA观察；观察器源码、依赖固定并在工作流构建/核SHA，不发送代理身份或应用数据。入口7条HY2当前SPKI均与旧pin不同，本机受DNS混入非公网地址/IPv6经TUN超时影响无法交叉确认，待面板独立观察；3条CA线路当前系统DNS与Cloudflare DoH一致，逐候选严格CA及双HTTPS全部通过，之前DNS失败本轮未复现，生产尚未改。

新增[受限维护driver](./.docker/upstream/maintain.py)与[事务助手](./.docker/upstream/recovery.php)：只接收固定计划SHA和key→候选摘要，先在线SQLite备份并保存字段/批准映射，按withdraw→apply_hidden→publish分步；CAS全配置摘要、并发漂移和未知提交结果拒绝重放，rollback仅恢复原出站且保持撤下。候选不自动成为信任值，CLI不接受任意IP/公钥；工作流目前仍只开放prepare，生产操作待明确候选及公开路径缓存就绪。Python、真实隔离SQLite事务、QUIC真实握手与race回归均在本地执行，提交`49ed292`已推送master且两文档按SHA回读一致；[专项CI](https://github.com/nanashiwang/Xboard/actions/runs/40382304664)80Python、22PHP及Go通过。[第四轮准备](https://github.com/nanashiwang/Xboard/actions/runs/40382305920)首次被QUIC测试中服务端Accept与客户端立即关闭的竞态拦下；仅测试改EarlyListener，8项race重复20轮通过，不延长生产超时。第二次执行进入面板后确认宿主manifest也缺失，仍未修改生产。

补充显式[audit/restore-scope](./.docker/upstream/scope_restore.py)：已有approved字节SHA、仓库固定allocation SHA、41唯一来源名和82条DB实际归属/全配置摘要交叉确认后，由操作者对具体审计ID/SHA执行一次性重建最小scope manifest。原子no-overwrite、复验漂移、私有intent/receipt；不是找回历史文件，也不是缺文件自动fallback，不改来源、公钥或DB。[审计40385752858](https://github.com/nanashiwang/Xboard/actions/runs/40385752858)确认41来源名摘要与历史一致，按固定审计ID/SHA人工执行的[范围恢复40386216148](https://github.com/nanashiwang/Xboard/actions/runs/40386216148)成功，仅创建宿主最小manifest，DB/公钥/来源指纹均未改。提交`aadc2b7`已推送master、两文档按SHA回读；[专项CI40385761571](https://github.com/nanashiwang/Xboard/actions/runs/40385761571)成功。

[候选准备40386468393](https://github.com/nanashiwang/Xboard/actions/runs/40386468393)成功保存41条当前状态（公开/启用均41），来源指纹40/41一致；[公开快照40386827060](https://github.com/nanashiwang/Xboard/actions/runs/40386827060)在fixed_agent_settings拒绝，未生成缓存或执行baseline。补充固定路径脱敏环境诊断，只输出权限/字段/URL类别、已安装内核摘要、保护器状态和IPv6存在布尔，不输出token/URL/地址、不改环境。

U01唯一来源差异已确定为server单字段：当前来源仅将server还原为原生产出站server，即精确命中旧approved SHA，其余名称/密码/端口/SNI/协议/客户端指纹/UDP/TLS声明保持。补充[显式地址来源接受](./.docker/upstream/accept_source_address.py)，只接受U01和指定新来源SHA，fresh HTTPS及唯一字段证明、两次全DB状态/批准/manifest核对、先私有备份再原子替换；最多更新U01.source_sha256，绝不批准pin或改DB，任何旧计划会失效须重prepare。提交`929c77e`已推送master、两文档按SHA回读；[专项CI40389230323](https://github.com/nanashiwang/Xboard/actions/runs/40389230323)192项Python及既有PHP/Go通过。[U01有限接受40389298625](https://github.com/nanashiwang/Xboard/actions/runs/40389298625)成功，仅更新U01来源指纹并保留私有备份；DB/公钥未改。[重新准备40390522476](https://github.com/nanashiwang/Xboard/actions/runs/40390522476)成功，全41来源精确匹配。

保护器撤下传输改为固定宿主manifest验证后与限定request经PHP stdin传输，摆脱容器副本依赖，保留41对ID、父子/标签、事务仅撤下；代码尚未生产部署。公开路径工具缓存探针2真实配置，隐藏后以严格TLS、双HTTPS、全新隔离内核验收，并绑定维护执行回执和实际全配置摘要；测试器失败不算撤销证据。受限工作流提供显式阶段选择，不自动批准候选或恢复公开。 本轮本地160项Python、22项恢复事务、8项撤下事务、Go8项race、PHP语法、actionlint及31篇笔记结构/链接检查通过；真实维护回执覆盖CA/null选择和浮点时间，健康未改节点另以prepare原状态绑定的baseline验收，避免为测试撤下健康项。

补充交叉观察：较早入口与独立网络证书有差异，随后对原59个固定候选在入口刷新，53次取得证书全部匹配独立网络，22个相较旧入口公钥变化、31个保持，6个两处均超时。仅证明观测时间间身份发生变化，不能据此推定定期轮换或网络因果。对U11/U38另做最新源DNS有限纯TLS补证；全41最终有可人工选择候选，U11/U25保留原pin候选，U13旧pin地址已不在源DNS且不是原生产地址，不作保留例外。候选仍未自动获信任，真实严格业务试连与生产恢复待执行。

[环境诊断40389221127](https://github.com/nanashiwang/Xboard/actions/runs/40389221127)确认固定探针配置结构正确但不符合工具仅0600的权限假设、面板无IPv6、现行metadata保护服务因缺容器manifest失败。新增`secure-probe-config`仅在固定服务静态root身份和文件归属/结构一致时把原文件收紧至0600，留私有元数据回执、内容不变、不重启。`import-reviewed`只接收绑定计划公钥的RSA-OAEP密文与两处观察摘要，解密留在面板内，复核41来源/额度/完整DB/批准文件后创建新私有候选计划；不改旧计划、DB或pin，不延长原2小时期限，不自动选择。面板无法观察IPv6，外部证据明确标注观察位置，不伪称面板DNS核验；新runtime保护器不能直接部署到该IPv4环境。此两项操作尚未执行。本轮224项Python回归、actionlint与31篇笔记结构/链接校验通过，专项CI及生产执行结果后续记录。

提交`2c4ed25`已推送master、两文档按SHA回读；[专项CI40392877110](https://github.com/nanashiwang/Xboard/actions/runs/40392877110)成功。[权限收紧40392886823](https://github.com/nanashiwang/Xboard/actions/runs/40392886823)因固定服务不是静态root而在任何写入前拒绝，原文件/服务保持。修正验收工具对既有服务读组的过严假设：只有固定agent路径允许root持有0600，或0640且gid精确等于固定已安装静态服务的有效组；拒绝符号链接、非root拥有、group/world写、未知/动态身份和读取期间漂移，私有计划/缓存仍要求0600。不为只读验证擅自chmod服务所需配置。

根代理显式逐条选择41个候选摘要，U11/U25保留旧pin；入口新隔离内核、并发3、严格上游与目标TLS、无DIRECT，全部41条双目标82/82返回204。39条字段需变更：地址23、pin34，其中两者18、仅地址5、仅pin16；3条CA政策保持，两条健康Trojan完全不变。实际DB出站SHA复读一致，入口服务active/running、PID202530/NRestarts0保持，临时进程/目录清理。此前两次runner配置权限预检均0trial、属于未测，不算线路失败。

[recipient40392896087](https://github.com/nanashiwang/Xboard/actions/runs/40392896087)及[有限加密导入40393914641](https://github.com/nanashiwang/Xboard/actions/runs/40393914641)成功；仅导入面板计划缺少的U13/U17/U26–U30七条人工选择身份观察，新私有计划保留原期限，DB/source/pin基线未变。节点修复和公开路径验收待下一步执行。 本轮236项Python回归、31篇笔记结构/链接与diff检查通过。

提交`8462ca6`已推送master、两文档按SHA回读，[专项CI40394442171](https://github.com/nanashiwang/Xboard/actions/runs/40394442171)通过。[公开配置缓存40394547247](https://github.com/nanashiwang/Xboard/actions/runs/40394547247)成功保存41条真实配置及内核SHA，[健康两条公开基线40394680416](https://github.com/nanashiwang/Xboard/actions/runs/40394680416)U18/U19双目标均通过。

首轮[撤下40394970830](https://github.com/nanashiwang/Xboard/actions/runs/40394970830)在候选契约校验前置拒绝，尚未备份或写入DB。原因是实际41出站均省略`tls.insecure`，sing-box的bool/omitempty默认严格校验，prepare/试连已兼容，维护driver/PHP却误要求显式false。已统一仅接受省略或false，拒绝null/true/非bool；保持原始字段形状，只更新已批准IP/pin。严格试验41条原配置及候选始终保留省略，摘要全量一致，因此前述82/82证据仍适用，不通过改TLS政策掩盖差异。

补充`sync-pins`：仅从已发布维护选择与实际DB完全一致的28条AnyTLS出站更新受限pin映射，必须绑定发布阶段公开成功报告的ID/真实文件SHA、完整回执链、全41当前状态和来源，旧map备份/缺失CAS、未知结果不重放，不从握手学习。补充旧保护器`inspect-legacy-guard`/`restore-legacy-guard`：仅当已安装两个脚本字节等于人工审读的metadata-only版本、宿主最小41范围和DB归属一致，才以0600无覆盖恢复容器清单，不替换保护器、不部署IPv6不适配的新runtime流程。两者尚未生产执行。268项Python、24项真实恢复PHP、12项旧清单PHP与工作流/笔记检查通过；后续专项CI和生产结果另记。

提交`b5f7704`已推送master并按SHA回读，[专项CI40395763940](https://github.com/nanashiwang/Xboard/actions/runs/40395763940)成功。[撤下40395772362](https://github.com/nanashiwang/Xboard/actions/runs/40395772362)完成39条在线备份及限定事务；等入口同步后[公开撤下验收40396712175](https://github.com/nanashiwang/Xboard/actions/runs/40396712175)39/39确认旧路径拒绝；[隐藏应用40397068146](https://github.com/nanashiwang/Xboard/actions/runs/40397068146)39条成功，只改23条地址/34条pin的重叠集合，仍隐藏，等待公开双目标验收。两条健康线路未变。

[旧保护器检查40396309980](https://github.com/nanashiwang/Xboard/actions/runs/40396309980)确认线上两脚本SHA与已审阅metadata-only版本完全一致，容器manifest缺失且专用父目录不满足条件。新增固定anchor/backups/scope的白名单权限诊断；在真实Laravel storage anchor下只为缺失的固定backups/scope逐层创建root0700目录，不创建anchor、不跟symlink、不chmod/chown现存目录；现存unsafe拒绝。271项Python、18项真实PHP目录/无覆盖回归及笔记/工作流检查通过，线上清单恢复待执行。

提交`a41cfbf`已推送master、两文档按SHA回读，[专项CI40397964021](https://github.com/nanashiwang/Xboard/actions/runs/40397964021)成功。首轮[隐藏公开验收40397973346](https://github.com/nanashiwang/Xboard/actions/runs/40397973346)34/39通过，U26/U29/U33/U34/U40两目标均失败；加此前健康两条为36/41，不是全部恢复。入口只读guard在实际41配置SHA均符合首轮选择时，AnyTLS25/28通过，三条明确runtime_public_key_mismatch。

对5条固定端点重新核对：三条TCP在两网络各三次共18次身份一致，两条QUIC两网络一致，源端点/有限DNS候选仍匹配。三条新证书生效晚于首轮82次业务试连；后续旧pin隔离重测均明确unrecognized remote public key。仅证明观测间公钥变化，不推定正常周期轮换，也不作为供应商独立认证。根代理显式选择5个新候选摘要，严格保留其他字段的新pin-only业务10/10成功；[fresh准备40399033918](https://github.com/nanashiwang/Xboard/actions/runs/40399033918)及[2条QUIC有限加密导入40400350314](https://github.com/nanashiwang/Xboard/actions/runs/40400350314)成功，原2小时期限保持，生产补修待执行。

新增合并验收账本：显式引用首轮39条apply_hidden、fresh全41隐藏快照与最多5条补修真实回执；重新验证全41来源/状态，不改写历史计划、时间、缓存或回执。新期限只来自fresh准备；初轮过期记录只作不可变历史。发布39条须先绑定隐藏阶段真实公开双目标成功报告，发布后再复验39条才可同步28条AnyTLS映射；原始两条健康线路不改，回退始终恢复首轮原出站并保持隐藏/停用。实际PHP派生117项一致，真实双维护链至verify→publish→verify→sync及失败/漂移回归通过；完整测试与生产执行结果继续记录。

303项Python回归通过；两轮链相关core14/adapter16/control17包含真实工具联动，117项PHP派生对照通过。旧清单修复的第二轮尝试确认`storage/app`本身缺失，前置拒绝且未写入；现仅允许在真实既有`/www/storage`下创建缺失app，直接继承其uid/gid及普通权限，随后创建root0700私有子目录及0600清单。既有目录不chmod/chown，缺storage、symlink、特殊权限位拒绝；25项真实无网络PHP回归含身份恢复/失败边界通过，16项Python旧清单回归、actionlint及31篇笔记检查通过。清单恢复及合并生产验收仍待执行。

提交`e3215db`已推送master并按SHA回读，两轮恢复工具[专项CI40401997831](https://github.com/nanashiwang/Xboard/actions/runs/40401997831)与笔记CI通过。5条补修[withdraw40401537519](https://github.com/nanashiwang/Xboard/actions/runs/40401537519)、[apply_hidden40401856118](https://github.com/nanashiwang/Xboard/actions/runs/40401856118)成功，仍隐藏。入口合并新5条与原36条精确配置SHA后，只读AnyTLS检查28/28通过，服务PID/NRestarts不变、临时目录清理；不能替代公开业务验收。

[旧清单恢复40402207185](https://github.com/nanashiwang/Xboard/actions/runs/40402207185)成功：缺失app继承原storage身份与0775，私有两层root0700、manifest0600且摘要一致；未改DB、pin、源码或执行保护器。[合并账本创建40402095237](https://github.com/nanashiwang/Xboard/actions/runs/40402095237)在读取graph时拒绝，未创建ledger或变更DB。CLI原先进入DockerBackend后才读stdin，初始化docker compose exec可能提前消费输入；改为先读取、限长解析及验证graph，再初始化backend，追加真实stdin耗尽场景和无效输入零backend回归，不放宽控制包或修改历史证据。

stdin入口修复提交`5401a8e`完成32项core/adapter及305项全套Python检查，首次push遇GitHub TLS错误，确认后重试成功、两文档按SHA回读。补充`inspect-environment`固定旧guard-state安全采样，只读已完成检查时间/最近抓取成功时间、fetch_ok与有界撤下数量；root0600、文件大小/防链接/双读漂移及JSON契约检查，绝不输出usage、错误原文、URL或凭据，不启动服务。20项inspector专项及311项完整Python回归通过；生产采样与合并公开验收待后续结果。

提交`9c6e1c9`已推送master并按SHA回读，[专项CI40403306088](https://github.com/nanashiwang/Xboard/actions/runs/40403306088)通过；stdin修复CI40403147961也通过，e3215db双架构镜像构建40401997574成功（未部署应用镜像）。[合并账本40403148046](https://github.com/nanashiwang/Xboard/actions/runs/40403148046)成功、未改旧记录；[保护器检查40403306144](https://github.com/nanashiwang/Xboard/actions/runs/40403306144)确认恢复后的自然执行checked_at=1793049497、fetch_ok=true、withdraw_count=0，timer active/waiting且service Result=success。

[隐藏公开验收40403406811](https://github.com/nanashiwang/Xboard/actions/runs/40403406811)在05:20（Asia/Shanghai）仅16/39通过；公开缓存/39配置SHA不变，DB仅原5补修变化，不能把退化归因新验收器。同期入口日志分类为34连接拒绝、4上游超时、6 session EOF、2 HTTP521；本时段无字面pin拒绝，不能把日志统一写为公钥错误。随后28纯TLS检查只13通过、15pin不匹配，DB/API全41精确匹配，PID不变。对本次23失败做两网络各两次观察：22个pin协议（15AnyTLS+7Hysteria2）均取得新身份、4/4一致且有效，与批准pin均不符；not_before集中UTC21:19:19–23，晚于前一次28/28通过，说明观测间同步变化，不证明供应商定期轮换。

第三轮[fresh准备40404707005](https://github.com/nanashiwang/Xboard/actions/runs/40404707005)全41 HTTPS来源/额度一致，22候选来源SHA逐条匹配。根代理逐项明确选择22摘要，严格pin-only隔离试连44/44成功，原字段/服务均保持。U41原固定IP与完整CA策略双目标2/2成功；入口系统DNS EAI_NONAME时CF严格DoH唯一答案仍是当前IP，没有换地址/加pin，先前521仍作为真实暂时故障记录。[健康两条复验40404525902](https://github.com/nanashiwang/Xboard/actions/runs/40404525902)U18/U19双目标通过；首次dispatch在GET workflow阶段TLS超时，确认无run后重发。

新增兼容schema2的有限有序修复链：base不变、最多3个真实repair引用，每次须引用前序ledger ID/SHA并恰追加一轮；前序必须hidden且无unknown intent，每轮全41快照精确接上前轮hidden，最后显式选择决定身份、原始字段始终来自首轮。最新fresh计划保持自己的2小时期限，旧计划仅作历史；所有引用去重排序加锁一次，拒绝循环/乱序/重复/跨范围。323项Python回归及独立351项真实PHP状态、3个execution摘要对照通过，旧schema1摘要完全兼容。第三轮生产应用和最终公开结果待记录，不把44次隔离试连当作公开恢复。

本轮有限生产恢复完成。提交`ddae83b`已推送master、README/progress按SHA回读，[专项CI40406197662](https://github.com/nanashiwang/Xboard/actions/runs/40406197662)323项Python、24项恢复PHP、8项撤下PHP、25项旧清单PHP及Go8项race通过；独立351项PHP派生摘要与旧schema1兼容已验证。[5条QUIC观察导入](https://github.com/nanashiwang/Xboard/actions/runs/40406639051)仅补候选，[第三轮22撤下](https://github.com/nanashiwang/Xboard/actions/runs/40406864003)完成备份，等入口同步后[22条隐藏应用](https://github.com/nanashiwang/Xboard/actions/runs/40407335781)成功。第三轮只改这22条pin，其余19条保持；U41保留原IP/CA策略。

[最终schema2账本](https://github.com/nanashiwang/Xboard/actions/runs/40407643890)绑定首轮39、第二轮5和第三轮22真实回执及前序隐藏账本；旧记录未改。入口10-27 05:51:13只读检查41条完整出站SHA匹配，28/28 AnyTLS公钥通过，PID202530/NRestarts0保持；这是独立身份检查，不代替公开业务。[发布前公开验收](https://github.com/nanashiwang/Xboard/actions/runs/40407903446)在10-27 05:53:06完成39/39、78/78请求通过，最长1.299秒；随后[恢复39条原始显示](https://github.com/nanashiwang/Xboard/actions/runs/40408195606)成功。

[发布后公开验收](https://github.com/nanashiwang/Xboard/actions/runs/40408688374)在10-27 05:58:49再次39/39、78/78通过；[两条健康线路最终复验](https://github.com/nanashiwang/Xboard/actions/runs/40408880824)在10-27 05:59:56完成2/2、4/4通过。两次最终运行合并覆盖全部41条、82次严格HTTPS请求，最长1.319秒；Cloudflare trace为200、Google为204，每条全新隔离内核，无DIRECT，目标及上游TLS保持严格，临时进程/目录清理。该证据来自服务端真实公开入口/监控身份，未冒充另一台电脑本地网络或UDP全量验收；套餐权限/倍率和入站鉴权不变，订阅节点数仍按套餐分配。

[批准AnyTLS映射同步](https://github.com/nanashiwang/Xboard/actions/runs/40409014215)绑定发布后成功报告和真实数据库，原map为缺失、CAS后仅创建已批准28条映射；未从握手学习、未改节点DB或来源指纹。整次恢复曾单独核准U01 source_sha256地址变化，不能统称来源基线从未变化。[最终保护状态](https://github.com/nanashiwang/Xboard/actions/runs/40409281879)显示旧metadata保护器在10-27 05:59:21自然执行成功、fetch_ok=true、withdraw_count=0，timer active/waiting；新版自动运行时守护未部署（面板无IPv6），本次运行时检查在实际入口只读执行。

原始在线SQLite备份、最初字段及各阶段request/intent/receipt保留在宿主私有维护目录。aggregate rollback已用真实事务回归验证，生产未执行回退：恢复首轮出站且保持39条隐藏/停用，不整库覆盖业务；已同步新pin map保留，原缺失事实在备份中。回退仍要求全41状态、批准映射及历史链一致；若发生漂移须先查明，回退后另验公开路径关闭。

本次观察到多次上游身份变化与暂时连接拒绝/521，因此只能确认上述时点全部通过，不能宣称供应商长期稳定问题已经解决，也不能推定证书变化是正常定时轮换。未来新公钥继续失败关闭并要求独立人工复验；一小时客户端更新只刷新Xboard下发配置。本轮运维工具与配置修复没有新客户端安装包，客户端仍为已发布0.1.6；没有部署应用容器或改香港入口并行工作。

最终收尾按固定清单清理54个本地敏感临时文件，3份运行日志精确脱敏后保留、1个临时空目录移除；回读删除结果和日志SHA均一致。生产来源、批准映射、私有备份/回退账本以及用户SSH私钥保持。五份收尾文档经独立证据复核，无阻塞项；31篇笔记校验、497处相对文件链接与暂存差异检查通过。本次仅提交运维收尾记录，没有新增应用构建或Release。

## 2026-10-27：卡皮巴拉订阅手动更新与自动周期

用户确认另一台电脑导入Xboard订阅，要求客户端有明确更新订阅按钮，并默认每小时自动更新。核对发现已有原生每小时配置更新，但“立即同步流量”调用账号refresh，未到周期不重新下载节点；账号synced_at每30秒更新，也不能代表配置时间。沿用[节点准备与测速决定](./.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)，保留[外接节点生产信任边界](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)。

- 首页新增“更新订阅”，调用独立refresh_subscription命令，绕过自动周期并先核对本人套餐；只有下载完整性校验及内核应用成功才更新配置时间并显示“订阅已更新”。请求期间阻止重复操作，旧revision响应不覆盖新状态，错误不会显示为成功。
- 帮助设置提供30分钟、1/3/6/12/24小时，默认3600秒；只保存到本机私有subscription.json，原生校验选项且保存成功才更新界面。损坏设置回到每小时并提示，写入失败保留原值。成功时间不冒充账号流量时间。
- 沿用原生每30秒的账号资格轮询，按配置成功的Unix时间检查周期；首次启动重新下载，休眠后到期补一次，时钟回拨重新检查，手动不受周期限制。没有新增前端自动下载定时器。
- 复用既有配置净化、摘要校验、Mihomo热加载、有效选择/自定义规则保留和错误回滚。普通自动下载失败继续使用有效旧配置；手动返回真实错误。明确认证失效与设备注销清理本地会话、停止内核；无有效套餐停止连接。保持系统代理开关与服务器公钥固定，不自动接纳上游公钥。
- 本地前端66项、脚本16项、类型检查/Vite构建及原生回归通过；新增真实回环HTTP经Account.config验证未到期自动不请求、手动立即请求、错误摘要不应用；覆盖周期/休眠/回拨、持久化失败、成功时间保持及认证失败关闭。原生测试中既有手动钥匙串用例仍忽略，不宣称现场钥匙串交互已验收。
- CUA开发预览检查正常1280×720、760×620最小窗口明暗、帮助周期默认/修改/恢复、更新中禁用和失败保留状态；截图保留在本机capybara-subscription-update-20261027。预览使用模拟数据，未替代另一台电脑或真实账号验收。临时布局夹具已移除，安装包不包含该文件。

实现提交 `8bbadf7419d39018783efc1a095e45d070d907cd` 已推送master，README/progress按SHA远程回读一致。首轮[发布构建](https://github.com/nanashiwang/Xboard/actions/runs/40364027032)的Windows原生检查在既有热更新集成测试中返回502而非204，未发布，剩余构建取消。测试跨模式及配置复用HTTP代理连接，回环服务只读一次请求就响应；按规则只影响新连接的既有契约，修正测试禁用连接池、完整读取请求头并显式切回blocking，保留204/拒绝/规则顺序/模式严格断言。日志不足以唯一归因于连接复用或短读，未修改生产引擎，也未用重试放宽断言。修复提交 `4d2e3254ce4901a5ecd7806b79dbdc996e872b47` 已推送；新非阻塞分段请求回归、原取消/分段回归及真实内核集成3项本机通过，第二轮Windows原生验证及安装包构建已通过。当前macOS共46用例（45常规、1既有手动忽略）；前次完整原生43通过，后续认证及fixture改动分别执行受影响集合，不将集合合计冒充新的完整运行。

正式[发布构建40365865195](https://github.com/nanashiwang/Xboard/actions/runs/40365865195)的四目标及publish均success，[0.1.6 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.6)已发布。标签与源码精确对应 `4d2e3254ce4901a5ecd7806b79dbdc996e872b47`，18附件完整下载大小及SHA-256、五份校验清单、四目标签名、更新索引和源码归档103个文件逐文件比对通过。CI原生全套结果：Windows/Linux各44通过、0失败、0忽略，macOS两架构各45通过、0失败、1既有手动钥匙串测试忽略。Linux在Ubuntu依赖下载耗时后正常完成，未降低检查标准。中文说明在[RELEASE_NOTES](./desktop/capybara/RELEASE_NOTES.md)，README/progress的实现及CI记录已推送并按SHA远程回读一致。

分发提交 `71b96a2a6d32b9ce2cb38aa3a1700c209c53104c` 已推送master，README/progress按该SHA远程回读一致；下载同步4项回归、31笔记工作流与改动链接检查通过。限定[静态同步40370716983](https://github.com/nanashiwang/Xboard/actions/runs/40370716983)已success，校验11个版本文件后最后原子替换应用更新索引。公开请求23项全部通过：taige.us的12个文件完整大小/SHA-256一致，两域更新索引字节均与Release一致且为0.1.6，两域五种安装包的128字节Range、总长度与包头均匹配；四目标签名随对应包保持已验证关系。同步前board默认Python请求曾403，使用核验请求头复查200，最终两域验收通过；未修改Cloudflare策略。

另一台电脑可在“帮助与设置→应用更新→立即检查”升级0.1.6，再在首页“更新订阅”；自动订阅周期默认1小时，仅在应用运行期间生效，休眠后到期补检查。此次仅同步静态安装包与应用更新源，没有部署应用容器或更新网站下载介绍页。生产外接节点配置未改，运行时保护器仍未部署，公开路径恢复未验收；本功能不解决服务器端旧pin/旧IP。另一台电脑的原生升级及真实订阅更新仍待用户现场验收。本次保留香港入口/TUN等无关改动。

## 2026-10-27：供应商原始订阅41条全量复测

用户指出此前仅测试8条，而原始订阅有几十条，要求逐条确认是否可用。重新抓取用户已提供的原始HTTPS订阅，返回200；46个条目中41条是真实代理，5条为流量/重置/到期/使用提示，与既有41条分配范围一致。提示不计入成功或失败线路，也未向提示项发起连接。沿用[外接线路决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)，本轮继续不修改生产配置、不接纳新公钥。

00:24–00:28（Asia/Shanghai）完成本机与入口两处原订阅隔离测试。入口sing-box 1.13.19，本机Mihomo 1.19.33；每次新进程、单一回环代理出站、无DIRECT回退，3并发、请求上限15秒。保留原始密码/SNI/TLS/uTLS、VLESS WS path/Host；入口仅在临时配置中选系统DNS首个IPv4，否则首个IPv6，本机内核允许IPv6。38条沿用源声明的skip-cert-verify，3条VLESS保留公共CA验证；HTTPS目标证书校验始终启用。首轮Cloudflare204，失败再测Google204及Cloudflare。未写生产文件或调整系统代理/TUN。

| 协议 | 真实线路 | 入口至少一次通过 | 本机至少一次通过 |
| --- | --- | --- | --- |
| AnyTLS | 28 | 27 | 24 |
| Hysteria2 | 7 | 7 | 2 |
| Trojan | 3 | 3 | 0 |
| VLESS | 3 | 2 | 2 |
| 合计 | 41 | 39 | 28 |

入口39条均在首轮返回204；两个韩国条目复核仍未成功。首轮及自动复核42次请求39成功，随后两条韩国各补两个目标，共计46次请求39成功；线路成功数为39/41，不将请求分母混入线路统计。本机首轮27/41，洛杉矶联通优化在复核时两目标均成功，最终28/41；69次请求29成功。两处不能互相替代，不能称作所有线路都可用。

- **韩国移动优化（S045）**：入口初测及复核共5次均curl35，内核明确上游TCP超时；没有公钥拒绝证据。本机3次亦未成功。此前00:01曾连通不代表当前状态持续有效，本轮不把新超时归为此前旧pin问题。
- **韩国CDN（S046）**：入口系统解析初次和3次复查均失败。Cloudflare公共DNS返回一个A候选，Google公共DNS未返回地址；临时采用该候选、保留原始SNI/WS/公共CA校验后，Cloudflare与Google目标均15秒超时（curl28）。没有足够日志细化为TCP建连、TLS或公钥故障。本机3次同样未成功；未修改机器DNS。
- 8条**名称标注IPv6**的线路入口全部通过、本机全部未成功。证据未保存实际选中地址族，因此不声称已验收IPv6协议，也不能单凭节点名把本机失败归因IPv6。本机另外未成功的5条为洛杉矶高速下载、加拿大、德国及两条韩国；13条本机失败都有内核超时分类，无证书/公钥拒绝分类。
- 原始源参数的HTTPS成功只证明该次业务可用，不构成38条跳过校验线路的新公钥认证，更不代表固定旧pin/旧IP的Xboard生产路径已恢复。生产保持原样，运行时检测器仍未部署；原8条生产参数的公钥/地址对照见[前次复验](#2026-10-27供应商原始订阅与生产固定出站对照)。本轮未重复检查41条生产出站或各套餐公开路径。

下表S序号仅为本次原订阅顺序，不能当作U编号、面板ID或用户套餐可见数量；5个提示项S001–S003/S029–S030不列入真实线路表。

| 本次序号 | 原订阅名称 | 协议 | 入口服务器 | 本机 |
| --- | --- | --- | --- | --- |
| S004 | 美国凤凰城\|高速下载 | anytls | 首轮通过 | 首轮通过 |
| S005 | 美国洛杉矶\|高速下载 | anytls | 首轮通过 | 3次均未成功 |
| S006 | 美国堪萨斯 | anytls | 首轮通过 | 首轮通过 |
| S007 | 新加坡1\|高速下载\|移动优化 | anytls | 首轮通过 | 首轮通过 |
| S008 | 新加坡2\|高速下载\|移动优化 | anytls | 首轮通过 | 首轮通过 |
| S009 | 日本cdn1\|电信高速\|2倍率 | vless | 首轮通过 | 首轮通过 |
| S010 | 日本cdn2\|电信高速\|2倍率 | vless | 首轮通过 | 首轮通过 |
| S011 | 2x专线-日本-1 | anytls | 首轮通过 | 首轮通过 |
| S012 | 2x专线-日本-2 | anytls | 首轮通过 | 首轮通过 |
| S013 | 2x专线-日本-3 | anytls | 首轮通过 | 首轮通过 |
| S014 | 2x专线-香港-1 | anytls | 首轮通过 | 首轮通过 |
| S015 | 2x专线-香港-2 | anytls | 首轮通过 | 首轮通过 |
| S016 | 2x专线-香港-3 | anytls | 首轮通过 | 首轮通过 |
| S017 | 2x专线-新加坡-1 | anytls | 首轮通过 | 首轮通过 |
| S018 | 2x专线-新加坡-2 | anytls | 首轮通过 | 首轮通过 |
| S019 | 2x专线-新加坡-3 | anytls | 首轮通过 | 首轮通过 |
| S020 | 2x专线-日本-4 (IPv6) | trojan | 首轮通过 | 3次均未成功 |
| S021 | 2x专线-香港-4 (IPv6) | trojan | 首轮通过 | 3次均未成功 |
| S022 | 2x专线-新加坡-4 (IPv6) | trojan | 首轮通过 | 3次均未成功 |
| S023 | 美国凤凰城\|hy2 | hysteria2 | 首轮通过 | 首轮通过 |
| S024 | 美国洛杉矶-1\|联通优化 | anytls | 首轮通过 | 复核通过 |
| S025 | 美国洛杉矶-2 | anytls | 首轮通过 | 首轮通过 |
| S026 | 美国洛杉矶-3 | anytls | 首轮通过 | 首轮通过 |
| S027 | 美国洛杉矶-4\|电信联通优化 | hysteria2 | 首轮通过 | 首轮通过 |
| S028 | 日本-3 | anytls | 首轮通过 | 首轮通过 |
| S031 | 加拿大 IPv6 | hysteria2 | 首轮通过 | 3次均未成功 |
| S032 | 英国 IPv6 | hysteria2 | 首轮通过 | 3次均未成功 |
| S033 | 法国 IPv6 | hysteria2 | 首轮通过 | 3次均未成功 |
| S034 | 德国 IPv6 | hysteria2 | 首轮通过 | 3次均未成功 |
| S035 | 卢森堡 IPv6 | hysteria2 | 首轮通过 | 3次均未成功 |
| S036 | 英国 | anytls | 首轮通过 | 首轮通过 |
| S037 | 卢森堡 | anytls | 首轮通过 | 首轮通过 |
| S038 | 加拿大 | anytls | 首轮通过 | 3次均未成功 |
| S039 | 德国 | anytls | 首轮通过 | 3次均未成功 |
| S040 | 法国 | anytls | 首轮通过 | 首轮通过 |
| S041 | 香港原生IP-1\|勿跑大流量 | anytls | 首轮通过 | 首轮通过 |
| S042 | 香港原生IP-2\|勿跑大流量 | anytls | 首轮通过 | 首轮通过 |
| S043 | 台湾1\|5倍率\|勿跑大流量 | anytls | 首轮通过 | 首轮通过 |
| S044 | 台湾2\|5倍率\|勿跑大流量 | anytls | 首轮通过 | 首轮通过 |
| S045 | 韩国\|移动优化 | anytls | 上游TCP超时，5次未成功 | 3次均未成功 |
| S046 | 韩国 cdn\|电信高速\|2倍率 | vless | 系统DNS失败；候选地址双目标超时 | 3次均未成功 |

入口前后服务均active/running，PID一致、NRestarts=0；两处自身临时进程/配置目录均为0。证据经源密码、端点、SNI、UUID和WS Host值扫描，未检出泄漏，原始订阅及私有payload已删除。只保留本机 `xboard-subscription-fullscan-20261027/` 中的 server-full-results.jsonl、server-korea-recheck.jsonl、local-full-results.jsonl 和脱敏postcheck。未验收代理UDP业务、持续带宽、长期稳定性或用户所在地网络；Hysteria2承载HTTPS不等于UDP业务验收。

本轮仅同步README、能力地图、进展及既有决策笔记，执行工作流、链接和diff检查；选择性中文提交推送master后按SHA回读README/progress-log。无程序修改、应用构建、生产部署、新版本或Release；客户端仍0.1.5，检测器代码仍de4ec6e。已有香港入口/TUN等无关改动保留。

## 2026-10-27：供应商原始订阅与生产固定出站对照

用户指出供应商原始订阅可连接，要求重新走订阅验证；确认不是Xboard自有订阅，并重新提供源URL。该HTTPS链接获取200、46个原始条目，按源名称唯一匹配当前可见8条AnyTLS，全部明确skip-cert-verify=true。URL/token不写入仓库或诊断日志，原始配置和测试payload只在0700/0600临时目录，完成后删除。沿用[既有决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)，不改变生产失败关闭边界。

00:01（Asia/Shanghai）从第一阶段入口，用同一sing-box 1.13.19、单一回环入站和固定出站，无DIRECT回退、2并发、每次15秒；每个节点/目标/变体都新启进程，避免AnyTLS连接池复用。8条各测Cloudflare204，新加坡两条另测Google204。原始source按系统DNS选首个IPv4（否则IPv6）并明确记录是否与生产固定IP相同；不声称所有DNS答案已验收。

| 对照组 | 成功/请求 | 结果 |
| --- | --- | --- |
| 当前原始订阅参数 | 10/10 | 8条Cloudflare、新加坡两条Google全部204 |
| 当前生产出站参数完整复制 | 0/10 | 六条公钥拒绝；香港02、日本02旧固定IP TCP超时 |
| 生产参数仅临时采用源证书策略 | 8/10 | 六条全部成功（含新加坡双目标）；港/日仍TCP超时 |
| 原始参数仅换回生产固定IP | 3/5 | 美国14、新加坡01仍可访问；港/日旧IP仍超时 |
| 生产参数仅换成本次源选中的IP | 2/5 | 只有港/日成功，且保留原pin、insecure=false；美国14/新加坡01仍被旧pin拒绝 |

总40次控制试验中23次成功，包含故意保留故障参数的对照，不能把23/40当作线路成功率。无schema、内核配置或fatal错误。所有8条的源/生产密码、SNI和端口相同；源开启uTLS、生产未开，但证书策略单变量对照保留原生产uTLS仍成功，因此此次六条故障无需用uTLS差异解释。

- **六条公钥故障**：美国14/15/16、新加坡01/02、韩国01的生产参数均记录公钥拒绝。保持地址、密码、SNI、端口和uTLS不变，仅在隔离进程移除旧pin并采用源声明的证书策略即成功；证明其业务上游可访问，同时证明固定信任仍阻断生产。原始订阅跳过校验的成功不等于新公钥获得独立认证，未把测试策略写回生产。
- **港02/日02地址故障**：当前源DNS答案不含生产旧固定IP。旧IP在原始/生产两套参数下都超时；只改变生产出站server为本次实际选中的源IP，保留原pin及全部其余参数，分别204成功。已有“保留旧公钥、仅更新已验证地址”的候选；不宣称旧IP永久退役，也不将一次结果推广到未来任意解析地址。
- 美国14、新加坡01本次源地址也与生产不同，但旧地址在源证书策略下仍可用、换到新地址仍被旧pin拒绝，不能把这两条误归为地址不可达。上轮只确认港/日TCP超时，此轮补齐为“生产固定地址当前不通，原始订阅选中地址可用”，不再把它们描述为供应商整条线路不可用。
- 本机独立Mihomo原始参数新连接为7/10成功（Cloudflare6/8，新加坡Google1/2），美国15/韩国01Cloudflare和新加坡02Google在本机curl35；保留本机网络差异，不用入口10/10覆盖该结果。23:55对运行中自有公开路径再测Cloudflare，新加坡01/02仍503，港02/日02仍504；原始上游可用与生产中转恢复是不同验收。
- 配置API认证仅有既有机器last_seen_at更新。生产配置、pin、systemd及客户端模式/节点/系统代理未更改，未执行保护器撤下动作。测试后服务仍active/running、MainPID=202530、NRestarts=0，临时进程与目录均为0；源凭据临时文件已清理。未读取线上guard-state，不推定旧保护器是否执行成功。
- 脱敏证据位于本机 `xboard-subscription-retest-20261026/` 的 server-paired-results.jsonl、local-source-results.jsonl、public-retest-results.jsonl；已对照源密码/端点/SNI扫描确认未泄漏。入口与本机均只测TCP HTTPS，没有UDP、持续带宽、长期稳定性或41条全量验收。

本轮仅更新README、能力地图、进展与既有笔记；工作流校验（31篇含既有未提交）、9处新增本地链接/锚点及diff检查通过；选择性中文提交推送master，推送后按SHA回读README/progress-log。没有生产部署、程序修改、应用构建或新版本/Release；客户端仍0.1.5，检测器代码仍de4ec6e。已有香港入口/TUN等无关改动保留。

## 2026-10-26：外接8条当前故障归因

用户追问当前外接节点为何全部不可达或超时。23:31–23:34（Asia/Shanghai）只读检查运行中客户端与第一阶段入口，沿用[外接决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)和已完成的身份检测，不部署、更改信任或切换客户端设置。

| 当前可见外接 | key / 后端→公开ID | 入口直接核验结果 |
| --- | --- | --- |
| 美国14、美国15、美国16 | U01 / 359→360；U02 / 361→362；U03 / 363→364 | 三条均 `runtime_public_key_mismatch` |
| 新加坡01、新加坡02 | U04 / 365→366；U05 / 367→368 | 两条均 `runtime_public_key_mismatch` |
| 韩国01 | U40 / 437→438 | `runtime_public_key_mismatch` |
| 香港02 | U11 / 379→380 | 8秒身份检查超时；独立TCP重试5.005秒超时，近15分钟同端点13条TCP超时日志 |
| 日本02 | U25 / 407→408 | 8秒身份检查超时；独立TCP重试5.000秒超时，近15分钟同端点10条TCP超时日志 |

- 本机运行中控制器为rule模式、14条VLESS（8外接+6自建）。Google204的5秒和12秒两轮，8条外接均503或504；新加坡换Cloudflare204仍503，外接日本02仍504。自建美国01/荷兰01对Cloudflare成功200，内核delay为519/540ms；日本01的Google及美国02的Cloudflare也失败，保留检测目标/个别线路波动，不把所有504都归于公钥。
- 本轮以既有SSH密钥、严格主机校验、绑定en0的连接成功读取入口。`xboard-extension.service` 为active/running，MainPID=202530、NRestarts=0；机器21节点接口返回41个启用后端，上述8条均在其中。新保护器未部署，未自动撤下它们；在线心跳、节点启用并不证明上游可用。
- 逐条读取8个当前后端配置，在入口内存中调用检测函数，未安装脚本、写配置或读取用户凭据。8条均AnyTLS、insecure=false、一个固定pin；六条用配置中的固定IP/端口/SNI成功取得证书，但SPKI不符合旧pin，说明身份拒绝确实存在。香港/日本在TLS握手之前的TCP连接仍不通，不能因未取到证书而判作公钥不符。配置API认证会正常更新机器last_seen_at；响应不单独作为进程内存配置快照。
- 近15分钟读取273行服务日志，共131条AnyTLS公钥拒绝、42条Hysteria2公钥拒绝、94条TCP超时、6条连接拒绝。共享upstream标签不能直接归因到某一个后端，故六条公钥结论来自逐端点握手；日志汇总只说明其他外接也有故障，未把本轮范围扩大为41条全部完成逐条核验。
- 六条身份拒绝的恢复需要先独立确认上游当前身份，再人工更新对应批准pin并验证真实公开路径；香港02/日本02先核实上游监听/可达性，现有证据无法区分对端停服、网络过滤或链路丢包。单纯提高客户端测速超时不能解决已经确认的公钥拒绝和TCP不可达。未采信新公钥、启用insecure、改系统代理/节点/模式或重启服务。
- 脱敏证据位于本机 `xboard-external-current-20261026/visible-server-results.jsonl`、`capybara-client-current-20261026/results.jsonl` 和 `cloudflare.jsonl`；只记录key/节点名/ID/布尔值/错误分类与计数，未保存机器token、上游密码或完整新旧pin。

本轮仅同步README、能力地图、进展和既有笔记。工作流校验（31篇含既有未提交笔记）、9处新增文档链接/锚点与diff检查通过；选择性中文提交并推送master，推送后按SHA回读README/progress-log；不修改程序、不重跑既已通过的业务测试或构建，不新增版本/Release，客户端仍0.1.5、保护器代码仍de4ec6e。已有香港入口/TUN等未提交改动保留。

## 2026-10-26：运行时 AnyTLS 公钥身份检测

用户要求补齐外接节点保护器对本次新加坡 `unrecognized remote public key` 的可执行检测，保持失败关闭、不接纳新公钥、不改生产配置。复用[既有决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)，在原笔记更新事实与取舍，未另立重复决定。

- 核对 guard.py、guard-apply.php、分配清单、历史 setup_guard/pin_cross/convert 生成逻辑及当天受限出站快照。原 approved.private 只含 key/两层 ID/来源名称与 JSON 摘要，没有运行时 pin；历史 pinned.private 已有 key/ip/port/sni/pin 可复用。公开清单 U04=365→366、U05=367→368，28 条 AnyTLS；未将当前观测公钥升级为批准值。
- 新检查按旧固定 IP/端口/SNI 握手，提取叶证书 SPKI DER→SHA256→Base64。订阅成功与抓取失败均执行，分类记录公钥不匹配、TCP/TLS/超时、工具/证书失败和映射异常；原元数据理由优先，失败只合并到原受限撤下事务。元数据24小时宽限不遮蔽身份拒绝；成功不自动恢复。非 AnyTLS 不声称已检查，未知 key 不扩大范围，输出不含端点、SNI、完整摘要或异常文本。
- 增加只读 `--check-identity`/可重复 `--key`，无订阅读取、状态写入或 Docker/数据库操作；操作说明与部署依赖见[运维](./docs/zh-CN/installation/upstream-extension.md#运行时-anytls-公钥检查)。本次不部署；后续需验证私有映射、同步 allocation.json，并评估原120秒service预算至至少180秒，不能只替换脚本后跳过缺失映射。
- 23:00（Asia/Shanghai）使用此前同日只读配置快照内的旧 pin，在本机执行新检测器检查 U04/U05。两个原端点均返回 `runtime_public_key_mismatch`，进程退出1，且未发送账号或业务请求。临时检查文件仅含旧批准值，执行后删除；未写入 Git。此结果是本机检测器对旧批准身份的现场拒绝，不等于当前入口进程内存快照、线上定时器执行或节点恢复。
- 本轮 SSH 初次因认证尝试过多被拒，限定唯一密钥后握手超时；未修改认证、服务或生产文件，也未将该失败描述为线上检查成功。检查范围以仓库、既有受限快照及本机TLS证据为准。
- 回归覆盖合成新加坡两条字段不变/公钥变化、同公钥换证、SNI与零应用字节、TLS/网络/工具/解析异常、缺失重复映射、抓取失败、撤下合并、不恢复、空范围不报成功及脱敏。[Upstream Guard Regression](./.github/workflows/upstream-guard.yml)在相关代码变更时执行，无生产凭据或公网节点依赖。

本地 `python3 -m unittest discover -s tests/Upstream -v` 全部25项通过（含9项真实回环TLS/工具故障检查）；Python语法编译、`python3 .agents/workflow.py verify`（31篇含既有未提交笔记）和diff检查通过。代码提交 `de4ec6ea542a01af1d0bb597c98354e616825419` 已推送 master；[专项回归](https://github.com/nanashiwang/Xboard/actions/runs/40346287483)、[笔记CI](https://github.com/nanashiwang/Xboard/actions/runs/40346286656)、[双架构镜像构建与推送](https://github.com/nanashiwang/Xboard/actions/runs/40346286565)均成功。镜像标签 `ghcr.io/nanashiwang/xboard:de4ec6e` 的远端 manifest 已核验含 linux/amd64 与 linux/arm64，索引摘要 `sha256:597fe240565423b15053df3c35ebb3a7f3f1b2e31b184399cd59d0a504f46332`。README/progress-log 已按该SHA从GitHub回读逐字节一致；24处新增本地文档链接/锚点已校验。远端回读曾遇TLS超时，改用JSON内容接口后完成核验，没有以超时或触发构建代替成功。生产未部署，真实公开路径恢复未验。该宿主保护脚本没有独立版本号、标签规范、附件或 GitHub Release 流程，本次不变更卡皮巴拉0.1.5，不借桌面发布流程制造无关版本；按 master 提交推送并核验既有镜像流水线，构建成功也不代表线上保护器已升级。已有香港入口/TUN等未提交改动保持原归属。

## 2026-10-26：Windows 0.1.5 美国01连接差异诊断

用户确认 Windows 0.1.5、v2rayN 已关闭退出，故障节点为美国01家宽，在 v2rayN 可用而自有客户端失败。未取得该 Windows 的完整错误和运行日志；不把另一任务的第三方 AnyTLS 公钥错误归因到这条自建节点，不把 macOS 成功当作 Windows 已修复。诊断取舍见[决定](./.agents/notes/implemented/process/2026-10-26-capybara-windows-diagnostics.md)。

- 审计两种订阅的 VLESS/WS/TLS 参数生成、Windows 内核打包及系统代理、独立节点延迟接口；没有找到足以确认本次 Windows 根因的代码证据。节点逐条测速不依赖系统代理开关。Mihomo 原生错误被界面简化为“不可达”，现有“复制诊断摘要”不足以定位出站失败。
- 隔离内核对照（不改运行中客户端）：将选择组设为故意不可达的回环地址，日本01与美国01仍测通，排除这两条 VLESS 测速必须依赖当前组所选节点的猜测。一次冷启动请求耗时9218ms但返回delay506ms，五秒期限可能误报；未因此扩大产品超时或改DNS。
- 新增独立 PowerShell 5.1 [脚本与说明](./scripts/capybara/README.md)：只读进程/系统代理状态、严格回环鉴权、入口 TCP/HTTPS、DoH HTTPS、Google 5秒/12秒及Cloudflare12秒、当前所选出口实际GET；有限内核警告只按固定类别计数，不保存原文、UUID、令牌或WS路径。所有HTTP请求均GET、不跟随重定向、不改变证书校验；不写系统配置。测速会更新临时历史并产生少量流量。
- 本机 PowerShell 7.6.9 的28项检查通过，真实TCP/HTTP/WebSocket夹具验证鉴权、重定向拒绝、头/正文超时、报告脱敏与分类；完整实际报告对照美国01：5秒504，12秒200/959ms，Cloudflare200/869ms，当前出口GET204。报告扫描未含运行配置秘密/UUID/WS路径。修正 PowerShell异步Task空结果意外输出后再验报告结构；Windows 5.1 CI与故障电脑实测分别待确认。
- 工具提交 `a20256e` 已推送 master，README/progress及脚本按该SHA从GitHub回读一致；[Windows PowerShell 5.1检查](https://github.com/nanashiwang/Xboard/actions/runs/40319157833)28项全部通过，笔记检查通过。修正报告结构后的第二次本机实测：Google5秒504、12秒200/525ms（总6231ms），Cloudflare200/449ms，当前出口GET204；报告为单一对象、秘密扫描通过。Windows CI为合成网络夹具，不代表用户电脑已测试或故障已恢复。
- 本轮为现场工具及证据记录，不修改桌面二进制、不创建0.1.6或部署生产。仍需用户在故障Windows上运行脚本并提供脱敏JSON，之后按结果修复并复验。临时证据位于本机 `/tmp/capybara-windows-diagnosis-20261026/`；不提交该目录或配置。保留香港入口/TUN等未提交内容。

## 2026-10-26：外接节点测速失败排查

用户反馈节点测速时外接节点显示不可达。现场客户端为 0.1.5、规则模式，14 个实际 VLESS 节点由自有入口转发，其中 8 条对应已批准的第三方拓展。复用本机受鉴权控制接口逐节点做小流量 HTTP 延迟检测，不开启系统代理、不切换节点或分流模式；生产仅通过现有密钥与严格主机校验读取服务状态和日志。沿用[外接决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)。

- 默认 Google 204、5 秒、4 并发：14 条中 4 条 HTTP 200、5 条 503、5 条 504。外接日本02成功；美国14/15/16、新加坡01/02、香港02、韩国01失败或超时。改为同目标 12 秒后，6 条自建中 5 条通过、美国02本轮503；8 条外接中美国14/15/16、新加坡01/02、韩国01仍503，日本02与香港02为504。两轮有波动，不把一次成功或失败当作长期状态。
- 新加坡01/02另测 Cloudflare 204、12 秒，仍均为503，排除仅 Google 检测目标故障的解释。Mihomo 503正文为 `An error occurred in the delay test`，504正文为 `Timeout`；当前客户端将非成功响应（除504）统一显示“不可达”，会丢失更细的根因，单靠界面不足以定位。
- 第一阶段 `xboard-extension.service` 为 active/running，自 2026-10-22 启动、NRestarts=0。同时间日志反复出现 AnyTLS `failed to create session: unrecognized remote public key`，明确是当前呈现公钥不符合固定信任值；另有 `16.106.32.105:7001` 约10秒 TCP建连超时，需单独处理。日志中的8076管理WebSocket超时是运维已记录的REST轮询降级场景，未将其作为此次出站失败主因。
- 仓库 guard 仅检查订阅额度、到期、条目名称及配置JSON指纹，不握手核验运行时TLS公钥，也不读取健康探针。因此证书变化而订阅字段不变不在此保护器的检测范围。本轮未读取线上guard-state、未核验最新供应商订阅/证书身份，不能断言已证明正常换证、额度状态或定时器本轮执行结果；换证、端点迁移、地址/SNI不符等仍需逐项核对。
- 后续恢复需先按公开/后端ID对照实际端点、SNI及已批准公钥，再核验当前身份；确认后更新受限映射并复验实际公开路径。TCP超时另查端点可用性。未关闭证书校验、未接纳新公钥、未重启或修改生产服务，也未更改客户端超时来掩盖失败；系统代理前后逐字节一致。
- 本轮仅补诊断记录与能力边界，执行笔记/链接及diff检查，不改应用二进制、不更新0.1.5版本或创建新Release。探测结果和脱敏服务日志保存在本机 `/tmp/capybara-node-diagnosis-20261026/`，不提交凭据、真实WS路径或私有配置。

### v2rayN 对照反馈与新加坡专项复验

用户补充：v2rayN 使用我们自己的订阅，真连接延迟/实际访问正常，并指出新加坡节点在卡皮巴拉不可达。报错服务器为第一阶段 `143.203.200.5`，服务 `xboard-extension.service`；两端均应通过自有 VLESS/WS/TLS 入口再到同一服务端第三方出站，不能用“v2rayN 直接连供应商”或“客户端不验证上游公钥”解释差异。

- 19:39:10、19:39:12（Asia/Shanghai）依次向**正在运行的**卡皮巴拉控制器指定新加坡01/02、`https://www.iana.org/`、12秒；均约2.3秒返回503。同一专项时间窗内服务器对 `www.iana.org:443` 恰有两条 AnyTLS `unrecognized remote public key`。这比此前共享 Google/Cloudflare 探测日志更具体，确认这两条专项请求的服务端公钥拒绝。
- 另以磁盘保存的节点配置启动临时回环 Mihomo，强制 MATCH 到各新加坡节点，对 `https://example.net/` 的延迟检测均503，curl真实HTTPS GET均为TLS连接中断；服务端同目标出现四条公钥拒绝。临时进程和凭据配置已在测试后清理，未改系统代理。此项只代表保存配置的独立复现：当前热重载只更新内存/控制器，不回写 runtime.yaml，因此不能单凭该文件证明正在运行的全部参数。
- 源码核对：General VLESS URI 与 ClashMeta YAML 的地址/端口/UUID/SNI/WS路径和Host同源，客户端整体保留proxy字段，未发现普通WS映射错位。未启用utls时两种导出的默认指纹有差异，ClashMeta还可能导出smux；保存的新加坡配置明确使用chrome，不能据此认定本次客户端差异原因。私有 `pin_endpoints.py` 的历史提取实现使用SPKI DER的SHA256再Base64，未发现把整张证书指纹误作公钥摘要；没有运行采信新公钥的脚本。
- 仍缺用户v2rayN当前加载的节点参数与同目标新请求证据。客户端最长约一小时配置更新门槛、测速标签无过期时间、测试目标和已有连接差异都是待核对条件，尚未证实其中任何一项解释本次分歧。不能把用户反馈改写成TCP Ping，也不能凭未逐请求对应的其他线路日志宣称全部外接不可用。
- 仅补充诊断文档，沿用0.1.5，不改生产配置、不重启服务、不发布新版本。专项结果保存在本机 `/tmp/capybara-node-diagnosis-20261026/active-sg-iana.txt` 和 `compare-sg.txt`；不提交私有节点路径或用户身份。执行笔记/链接与diff检查，提交推送后按SHA回读README与本文件。

### 登录入口核对实际端点与固定公钥

用户提供既有 `flawless_la_02.pem` 并明确要求登录检查。本轮使用该SSH密钥与严格主机校验进入 `143.203.200.5`，未输出或复制密钥内容。SSH登录密钥与报错的第三方TLS公钥是不同层次；服务仍active/running，MainPID=202530、NRestarts=0。

- 通过机器21已有认证读取后端365/367当前下发配置。两条均为AnyTLS，固定不同IPv4端点及各自SNI，TLS未配置insecure；旧SPKI摘要均以 `0u2gtx8o` 开头。此配置读取接口认证会更新机器last_seen_at，除此没有更改节点配置、认证信息或服务状态；不把配置API响应单独当作运行进程内存快照。
- 从入口服务器使用配置中的端点/SNI各采集两次公开证书，本机另各采集一次，全部返回同一以 `Mrj1zpR4` 开头的SPKI摘要，均不匹配旧固定值，且与此前指定目标的公钥拒绝日志一致。证书采集不发送上游账号或业务流量，不修改生产信任；完整端点/SNI/摘要仅保留本机诊断文件，不写入公开仓库。
- 当前证书subject/issuer为空，有效期起点为2026-10-22 05:39:20（Asia/Shanghai）。这只能补充观测，不能证明实际签发/轮换时间或独立供应商身份；本机与入口观测一致也不等同于供应商认证。已明确的故障是旧固定值与当前呈现公钥不一致，尚未更新pin或运行历史采信脚本。
- 结果保存在本机 `server-outbounds.txt`、`local-cert-compare.txt`（均位于 `/tmp/capybara-node-diagnosis-20261026/`），只包含白名单诊断字段，没有token、UUID或密码。后续恢复应取得已批准上游当前身份依据，再更新相应受限固定值并按真实公开路径复验；v2rayN差异仍需实际配置/请求证据，不能由此次服务器检查直接解释。
- 仅同步诊断文档和现有决定，执行笔记/链接与diff检查；客户端仍0.1.5，无二进制改动、构建或新Release。保留其他任务的Windows诊断提交和香港入口/TUN未提交内容，选择性提交并推送后回读README与本文件。

### 用户提供当前上游订阅后的复验

用户要求检查是否已恢复，并提供当前上游HTTPS订阅。仅使用其授权地址获取一次配置，返回200、46个原始条目；本轮只测两条新加坡，不把所有条目都当作已验收节点。URL、令牌、密码和原始配置均不写入Git或诊断输出，临时凭据文件0600、目录0700，完成后已删除；保留的摘要仅有节点参数白名单和测试结果。

- 运行中卡皮巴拉对新加坡01/02的默认5秒Google检测仍为503，耗时约3.45秒、2.49秒；配置API旧pin与证书当前SPKI依然不匹配。入口近期日志继续出现同一当前SPKI的公钥拒绝，没有恢复依据。
- 原始订阅的新加坡条目均为AnyTLS、`skip-cert-verify=true`、chrome指纹；当前域名从入口解析到生产已固定的相应IPv4。服务器内存对比确认两条源密码、SNI、端口与现有后端一致，只输出布尔结果，没有输出密码或完整响应。
- 本机使用原订阅隔离Mihomo、显式HTTP代理、MATCH到指定节点进行真实GET：新加坡01的Cloudflare返回204，其Google以及新加坡02两目标均TLS连接中断（curl35）。此结果保留，不能把本机网络路径宣称稳定。
- 22:30（Asia/Shanghai）从第一阶段入口服务器再按相同原订阅启动临时回环sing-box，固定两条出站、无DIRECT回退。新加坡01的Google/Cloudflare分别204、约0.756/0.376秒；新加坡02分别204、约0.793/0.390秒，curl均退出0。临时测试沿用供应商声明的跳过上游校验，仅用于区分源线路可用性；没有把该开关或新公钥写入生产。
- 结论：本轮从入口直连原始上游4/4成功，现有公开中转仍被旧pin拒绝；不是地址或密码变更，也不能用源订阅成功替代公开路径验收。生产恢复仍需确认当前身份信任依据并更新对应固定值，再复测公开线路；用户此前自有订阅在v2rayN的成功结果仍未获得同配置新请求对照。
- 临时内核、配置已清理，系统代理与基线一致。仅同步诊断记录，执行工作流/链接和diff检查，保持客户端0.1.5且不发布新Release。证据保留在本机 `current-upstream-result.txt`、`server-current-upstream-result.txt`、`current-upstream-summary.json`、`server-outbounds-recheck.txt`；提交推送后按SHA回读README与本文件。

## 2026-10-26：卡皮巴拉0.1.5官网更新分发

用户反馈另一台电脑 v0.1.2 手动检查仍显示无新版本。现场请求 `https://taige.us/downloads/capybara-latest.json` 返回 0.1.2，四目标下载地址也均为 0.1.2；已发布的 GitHub 0.1.5 尚未同步到客户端实际使用的官网源。此次补齐既有 0.1.5 分发，不重新编译或新建桌面版本，不修改六小时检查逻辑。手动检查绕过周期并带时间戳查询参数；版本未变时正常显示“已是最新版本”。

- 12 个卡皮巴拉文件的大小、SHA-256 和来源取自正式 Release 元数据，保留 6 个第三方文件与旧包；索引仍为最后一项，附件或签名检查失败不会发布索引。
- 下载页目录、对应回归与下载教程同步为 0.1.5；文章 5 使用旧正文 SHA-256 防冲突、写前备份，不改其他文章。沿用[既有分发决定](./.agents/notes/implemented/feature/2026-10-23-capybara-client-downloads.md)和[更新机制](./.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)。
- 本地下载同步 4 项、教程同步 4 项及 PHP 下载页 13 项 / 131 断言通过，工作流 30 篇笔记与链接检查通过；镜像、静态分发、页面部署及线上更新检测结果如下。保留香港入口/TUN 等无关未提交改动，选择性暂存本次内容。

生产分发终态：

- 分发提交 `ec6d578f5f8dae388e53faeed8e7e5004e201a23` 已推送 master，README / progress-log 按精确 SHA 从 GitHub 回读一致。[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/40307395858)、[网站检查](https://github.com/nanashiwang/Xboard/actions/runs/40307395840)与笔记检查通过；不重发客户端 Release，继续使用 [0.1.5](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.5)。
- [安装包同步](https://github.com/nanashiwang/Xboard/actions/runs/40307916180) 成功，11 个版本化附件全部校验后最后原子发布更新索引。taige.us 与 board.taige.us 带检查时间戳的索引均与 GitHub 0.1.5 字节一致。主站 12 文件全部完整下载、大小与 SHA-256 一致；用 0.1.2 配置中的公钥校验四平台新包签名通过，旧版与新版使用相同更新地址和公钥。主备域五种安装包共 10 项 Range 均返回 206 / 128 字节且总大小正确。
- [下载页部署](https://github.com/nanashiwang/Xboard/actions/runs/40308162110) 先验证数据库备份 `before-deploy-imm_sx5e.sqlite`，无新增迁移，容器 Healthy 且实际 revision 为 `ec6d578f5f8dae388e53faeed8e7e5004e201a23`。浏览器正式页确认 Windows/macOS 展示 0.1.5 正式版和正确安装链接；截图保留本机 `.codex/visualizations/2026/10/26/capybara-update-015/downloads.png`。
- [教程同步](https://github.com/nanashiwang/Xboard/actions/runs/40309882467) 成功，按旧正文哈希和写前备份只更新文章 5，不改其他文章。已安装 0.1.2 可立即手动检查，无需等待六小时；本轮没有操控用户另一台电脑或替用户确认安装，因此不声称远端安装升级已实测。
- 网络边界：首次 Actions 派发超时后先确认没有创建运行，再重试成功；Linux AppImage 首次公网下载超时，重试后完整摘要与签名通过。初次本地 PHP 使用已有预览容器配置停滞，停止该测试进程后改用独立配置缓存路径与内存 SQLite，13 / 131 通过。未把中途超时当作终态成功，也未跳过任何最终校验。最终仅补验收文档，不再构建、发版或部署。


## 2026-10-26：卡皮巴拉统一页面框架

用户反馈从首页进入其他页面时 Logo 明显向左上偏移。复现 1180×748：首页 Logo 位于 (32,45)，套餐页为 (23,30)，左移 9px、上移 15px。原因是 scenic-shell 仅首页启用，侧栏外边距、宽度、内边距与响应式断点切回旧样式。本次所有页面复用同一外框和侧栏；仅首页内容使用固定高度的 home-main，其他内容区保留纵向滚动，切页归零滚动位置；不重挂更新组件或改变业务状态。更新[现有首页决定](./.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)。

- 本地前端 57 项、网页/发布脚本 16 项与 TypeScript/Vite 构建通过；未为样式添加镜像断言。
- CUA 1180×748、760×620、850×700、1024×768、1600×1000 五种尺寸，首页/套餐/邀请/帮助/账户五页 Logo 与侧栏坐标逐一相同，无页面横向溢出。深色最小窗口及未登录套餐通过。帮助页滚动至 538.5px 可见更新按钮，Logo 保持 y=31，切到套餐后内容滚动归零；首页 31 节点滚动至 1860px 时 main/page 保持 0。
- 实现与版本提交 `2f46c490f1b6a6658490de70cdd9f934dee99535` 已推送 master；[0.1.5 四目标与发布](https://github.com/nanashiwang/Xboard/actions/runs/40303528886) 五个 job 全部成功，[正式 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.5) 的 18 附件全部上传。五份摘要清单与 GitHub SHA-256 一致，11 个清单/签名/索引/源码附件完整下载校验，四目标签名与更新索引、中文说明一致；100 个源码文件逐一对应实现提交，标签正确。大型安装负载由 GitHub 摘要及 CI 验签覆盖，未宣称本地逐包安装。
- 本机从相同提交构建 macOS App，版本与 ad-hoc 签名通过；备份 0.1.4 后安装 0.1.5。沿用官网现有会话完成客户端授权，授权页自动关闭，账号与 17 个节点恢复。原生首页/套餐/邀请/账户/帮助五页侧栏和 Logo 一致；帮助页键盘 End 可滚到底部，切回首页恢复正常。截图保留在本机 `.codex/visualizations/2026/10/26/capybara-shared-layout/`；系统代理前后相同，未连接或购买套餐。
- 原生鼠标坐标/滚轮工具报 noWindowsAvailable，使用可访问性导航及键盘完成页面与滚动验收；窄屏和深色几何在浏览器预览验收，Windows/Linux 原生界面未实测。原生主题已恢复浅色，未改开机自启等用户设置。
- 工作流 30 篇笔记及链接检查通过；实现提交 README/progress 已按精确 SHA 从 GitHub 回读一致，本次补记同样选择性暂存、推送后回读。官网分发未纳入本轮，官网更新源此前验证为 0.1.2；保留其他任务的香港入口/TUN 未提交内容。

## 2026-10-26：卡皮巴拉连接按钮恢复左侧

用户反馈新版一键连接按钮覆盖卡皮巴拉，希望恢复原位置。定位为首页固定视口的 780px 高度断点将按钮放到第二列；现恢复左侧标题下方，保留原连接处理、分流卡及两列快捷入口。插画采用尺寸容器按实际剩余高度适配：低于 250px 时连接文字横排，低于 175px 时收起装饰标题，保留状态和操作；避免提示栏挤压导致按钮/注册入口被裁切。更新[既有首页决定](./.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)。

- 本地前端 57 项、网页/发布脚本 16 项通过，TypeScript/Vite 构建通过。仅修改首页 CSS，不新增模拟样式断言。
- CUA 预览验证 1180×748（常用原生内容区）、1280×720、760×620、1600×1000：按钮位于左侧且完整；最小窗口未登录/注册、同步异常、明暗主题通过。31 节点列表内部 scrollTop=804，页面/main 均为 0；不将模拟数据预览记作真实连接验收。截图保留在本机 /tmp/capybara-button-left-1180.png。
- 与分流任务协调：0.1.3 在取消请求完成前已生成正式 Release，保留既有标签；本修正提交后由该任务统一升 0.1.4 发布、安装和原生验收。修复提交 `a3eaaa1`、版本提交 `83c9a93` 已推送 master；后续 0.1.4 四目标与 publish 全部成功，18 附件已核验且本机完成安装。原生未登录/已登录首页均确认按钮在左、插画无遮挡，截图 `/tmp/capybara-routing-work/native-v14-home-final.png`；完整发布和分流验收见下节。官网更新源保持 0.1.2，香港入口/TUN 无关改动保留。

## 2026-10-26：卡皮巴拉分流模式与自定义规则

用户指出当前客户端无法修改分流方式和规则。现有首页只显示规则说明，净化配置硬编码 mode=rule，且节点列表隐藏 GLOBAL；直接切换模式还会遇到 Mihomo GLOBAL 默认选择 DIRECT 的问题。本次增加规则、全局、直连模式和结构化自定义规则管理，复用独立节点锁、受限配置和系统代理生命周期。规则在订阅规则前按顺序匹配；全局出口明确选择真实目标。取舍见[分流决定](./.agents/notes/implemented/feature/2026-10-26-capybara-routing.md)。

- 本地合并快照：前端 57 项、网页/发布脚本 16 项、Rust 34 项通过，另 1 项既有手工钥匙串测试跳过；TypeScript/Vite、cargo fmt 与笔记结构检查通过。固定 Mihomo 混合端口实际请求覆盖三模式、全局不回退直连、用户规则优先和订阅刷新保留；失效目标修复、旧快照不覆盖新全局节点、保存失败、150000 字节落盘边界有回归。
- 独立预览完成规则编辑/保存/重开/取消、明暗、全局节点切换；与新版固定布局合并后 1280×780 和 760×620 的四个分流入口可见可点击，无横向溢出。过渡中的截图不作为稳定深色证据，稳定计算样式与截图已复验。
- 通知与邀请 0.1.2 已完成发布、官网分发和安装验收（终态 74f9e17），本次分流接续发布 0.1.3。实现与检查完成，提交/推送、四目标 Release 和本机安装结果后续追加。
- 通知与邀请已分别提交 95b0e11、8fe76fd；0.1.2 发布准备为 bdb2c78。本次快照基于这些功能合并检查，分流使用独立提交和后续版本；香港入口/TUN 无关改动保持原样。
- 模式作用于被系统代理接管的新连接；直连不等于关闭系统代理。未新增 TUN、原始 YAML 编辑、外部规则集或进程规则。官网更新源和已安装版本不随 GitHub Release 自动改变。

- 首次发布提交 `2202819` 已推送 master，README/progress 已按 SHA 从 GitHub 回读一致。[首轮发布 40289068129](https://github.com/nanashiwang/Xboard/actions/runs/40289068129) 的 ARM/Intel/Windows 成功、Linux 原生回归失败，publish 跳过，没有生成 Release。Mihomo 先启动控制器再加载配置，原 `/version` 就绪判断过早；正式 worker 与测试现共用完整配置就绪等待，匹配模式、端口、节点/组、GLOBAL 选项及规则数量，并实际连接混合端口。保留 35 秒上限、鉴权失败、取消与进程退出处理；新增三个延迟初始化/鉴权/端口/超时回归，全套 Rust 33 项通过、1 项既有手工测试忽略，格式检查通过。版本仍为尚未发布的 0.1.3，修复后重新构建。

- 就绪修复 `72e4d81` 已推送且 README/progress 按 SHA 回读一致。[第二轮发布 40290686129](https://github.com/nanashiwang/Xboard/actions/runs/40290686129) 的 ARM/Linux/Windows 成功，Intel 在新增模拟控制器测试失败，publish 跳过，仍未生成 Release。测试服务器曾把一次 TCP read 当成完整请求头，断言失败后清理线程再次 panic；本次只修测试夹具，完整读到请求头结束、跳过已取消连接、显式报告线程错误并避免清理二次 panic，保留 Bearer 鉴权断言。新增真实 TCP 分片与取消回归，取消依赖机器调度的精确重试次数断言；生产就绪期限和鉴权处理不变。全套 Rust 34 项通过、1 项既有手工测试忽略，核心专项连续 20 轮通过，继续使用尚未发布的 0.1.3 重新构建。

- 测试夹具修复 `707453a` 已推送，README/progress 按 SHA 回读一致。[第三轮 40293113078](https://github.com/nanashiwang/Xboard/actions/runs/40293113078) 四平台构建全部 success；收到按钮位置反馈时请求取消，取消生效前已创建 [0.1.3 正式 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.3)，故 Actions 终态 cancelled 不等于未发布。实际下载全部 18 附件并验证 GitHub 大小/摘要、5 份 SHA256 清单、四目标签名和更新索引；源码 ZIP 的 100 个文件及标签均对应完整提交 `707453ae6bb86483e1b5c49b1323eba04eef2552`。保留正式标签，不覆盖已发布版本。
- 按钮左置修正 `a3eaaa1` 已合入 master，前端 57/脚本 16、TypeScript/Vite 与四尺寸预览通过；以此基线统一更新版本为 0.1.4，并在说明中明确未启动内核时先保存、下次准备节点生效。0.1.4 的正式发布与本机验收终态如下；本轮不更新官网分发，在线更新源和下载页仍为 0.1.2。

- 发布终态：`83c9a937bdba94f65c2ae86841b84420a8ed78c1` 已推送 master，README/progress 按该 SHA 从 GitHub 回读一致。[0.1.4 发布 40297503331](https://github.com/nanashiwang/Xboard/actions/runs/40297503331) 四目标构建和 publish 全部 success，生成 [0.1.4 正式 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.4)。实际下载全部 18 附件，GitHub 大小/摘要、全部 SHA256 清单、四份更新签名与索引一致；标签及源码 ZIP 的 100 个文件逐字节对应发布提交。新版前端 57/脚本 16、类型/Vite、版本一致性、Cargo 锁及格式检查通过，CI 完整原生检查通过。
- 本机终态：旧 0.1.2 app 已备份，正式 ARM64 归档先验证更新签名、包内路径、版本及代码签名，再正常退出并确认 app/worker/core 均结束后替换；安装二进制与 Release 解包结果一致。官网现有账号常规授权成功，未连接即恢复 17 项节点；原生按钮位于左侧且未遮挡插画，分流入口完整可见。
- 原生分流验收：切换全局后显示 14 个真实节点，改变出口与实际 GLOBAL 选择一致；新增保留域名拦截规则、重开并修改后保存，控制接口确认对应 DomainSuffix/REJECT。正常退出重启后，登录、全局模式、所选出口和规则同时恢复；切回规则、直连时内核 mode 与 UI 一致。最终删除测试规则、恢复规则模式及初始全局出口，规则数回到原 200 条；系统代理与升级前逐字节一致，全程未启用一键连接。证据及验证报告保留在 `/tmp/capybara-routing-work/`。
- 验收边界：固定 Mihomo 的真实混合端口流量回归与本机 UI/控制接口验收分开记录，本轮未重复接管系统代理或进行真实付费；Windows/Linux 原生桌面未实测，四目标构建和检查已通过。官网分发、下载页与文章没有改动，不能把 GitHub Release 当成在线更新源已升级；最终仅补中文验收记录，不再发新版本。

## 2026-10-26：卡皮巴拉邀请好友与首页适配

用户要求客户端支持邀请，并指出首页内容少却可以上下移动；节点较多时应保留列表滚动。邀请复用官网数据与注册归属，首页消除各区域最小高度叠加和窄窗口单列堆叠造成的溢出。取舍见[邀请决定](./.agents/notes/implemented/feature/2026-10-26-capybara-invitations.md)与[首页决定](./.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)。

- 新增受设备与账号权限保护的邀请概览、生成和分页明细接口。网页/客户端共用生成额度并用用户行锁保护；只返回本人邀请码和汇总，不暴露被邀请人的身份或订单号。生成必须主动点击，超时只读取确认，不自动重放写入。
- 客户端提供复制链接、二维码、邀请码切换、注册人数和三项佣金统计、奖励规则与分页记录；注册关闭、额度耗尽、未登录、空态和失败重试均有明确反馈，注销/换号丢弃迟到数据。
- 首页固定在窗口内，连接、当前节点、流量和测速控件随高度收紧；节点列表独立滚动且限制滚动传递。760×620 下 body/main 都是 620px，主页面滚动位置保持 0，31 项长名称列表可滚动到 1240px，底部流量边界 606px。网络异常、钥匙串提示、流量耗尽及明暗主题已在 CUA 预览验证。
- 本地完整 Desktop 后端 68 项 / 617 断言通过（新增邀请 8 项）；基于通知提交 95b0e11、排除后续分流的独立快照前端 50 项、脚本 16 项、Rust 23 项通过，1 项已有人工钥匙串测试忽略；类型检查与 Vite 构建通过。
- CUA 验证邀请页明暗、窄屏、复制反馈、二维码切换、生成与额度、未登录/失败状态；公开官网注册页正确带入示例邀请码，未提交注册。此为预览及契约验收，真实账号邀请数据与安装版另验；没有向联系人发送邀请或办理资金操作。
- 本轮提交与推送后，与系统通知统一发布 0.1.2。后端邀请接口必须先部署再分发；四目标构建、Release 附件、官网分发、真实账号及本机安装尚待统一发布任务确认，不能以本地测试替代。分流按用户指定安排后续版本，相关工作树改动保留。最终已随 0.1.2 发布安装、上线接口和官网分发，真实本人已有邀请码、二维码与复制通过，详见下节终态。

## 2026-10-26：卡皮巴拉0.1.2发布与上线

按用户明确顺序，先发布通知和邀请，分流另发后续版本；本轮合入首页固定视口适配。通知提交 `95b0e11`、邀请/布局 `8fe76fd`，版本统一为 0.1.2 正式版。发布从暂存树导出的干净快照构建，确认不含 Routing.tsx、routing.rs 或相关原生命令，保留工作区的后续分流和香港入口/TUN 内容。

- 合并快照前端 50 项、脚本 16 项、Rust 23 项通过；人工钥匙串测试忽略 1 项，cargo fmt、TypeScript/Vite 构建通过。完整 Desktop API 68 项 / 617 断言由邀请任务验证；通知源真实返回 total=0。
- 通知、邀请与首页明暗/760×620 交互验收分别见对应记录。通知提交的四平台 CI、官网检查、镜像和笔记检查均 success；0.1.2 正式 Release、服务器邀请接口、官网安装包及本机原生验收仍在进行，以下终态单独追加。

发布与分发准备：版本提交 `bdb2c78` 已推送 master，README/progress 按 SHA 从 GitHub 回读一致。[Release run 40285611240](https://github.com/nanashiwang/Xboard/actions/runs/40285611240) 四目标与 publish 全部 success，生成 [0.1.2 正式 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.2) 18 附件。校验全部上传状态与 SHA256 清单、四目标签名索引、发布标签及源码内容；本地完整读取 11 个小文件/源码，其余大包由 GitHub 摘要与发布步骤的签名校验覆盖。重复普通 push 打包主动取消，不影响正式发布。下载时有间歇 TLS 超时，重试后完整校验通过。

本机从干净快照构建安装 0.1.2，签名验证通过，旧 0.1.1 已备份。未登录即可读取官网零条公告，刷新正常；Chrome 既有账号授权后网页自动关闭，客户端未连接即显示 17 节点。系统代理与验收前逐字节相同。邀请真实数据和安装后重开仍待配套接口部署完成。

本次分发准备 12 个卡皮巴拉文件（更新索引最后），不改变第三方下载；下载页及文章 5 更新到 0.1.2，文章采用当前旧正文 SHA256 保护。下载页 13 项 / 131 断言、下载/知识库同步 8 项测试通过。先部署已完成镜像的配套邀请接口，再同步官网安装包与更新索引，最后上线下载页；生产终态稍后追加。

生产终态：邀请接口先由 [40286770087](https://github.com/nanashiwang/Xboard/actions/runs/40286770087) 部署 `bdb2c78`，在线数据库备份 `before-deploy-0mgfz49i.sqlite` 验证通过且 Healthy；之后 [sync-downloads 40287054015](https://github.com/nanashiwang/Xboard/actions/runs/40287054015) 下载校验 12 个文件，更新索引最后发布。主备域 `taige.us` / `board.taige.us` 在线索引与 Release 字节一致（0.1.2、四目标签名）；五种安装包 Range 请求均为 206 / 128 字节且总大小正确。[文章同步 40287432498](https://github.com/nanashiwang/Xboard/actions/runs/40287432498) 只更新文章 5，备份 `knowledge-before-client-guides-1793000566-3144112.json`。分发提交 `a0915f8` 的双架构镜像完成后，[最终部署 40287633250](https://github.com/nanashiwang/Xboard/actions/runs/40287633250) 先验证 `before-deploy-28uqkk6d.sqlite` 备份，再切换至 `a0915f83b25b1a3af41bdb0bd8deefcb2df65e7d`，Healthy 与实际 revision 一致。CUA 正式下载页确认 0.1.2 正式版及正确链接；该提交 README/progress 已从 GitHub 按 SHA 回读一致。

原生最终验收：安装 0.1.2 后公开通知真实读取/刷新成功，现有公告为零；既有官网账号授权完成后标签自动关闭，未连接即读取 17 个节点。生产邀请页读取本人已有邀请码及额度、奖励比例、统计和空明细；二维码实际显示，点击“复制邀请链接”成功，不生成新码、不发送邀请。明确退出再打开，自动恢复登录和节点；手动更新检查显示“已是最新版本”，界面保留每六小时说明。系统代理与验收前逐字节一致。首页在原生 1180×780 及短暂同步错误横幅时完整容纳关键操作，服务切换后的同步异常自动恢复。

验收边界：首页滚动在浏览器四种窗口尺寸与 31 项列表验证；原生界面读取/截图/点击正常，但 CUA 滚轮操作返回窗口不可用，未将该操作记为原生通过。Windows/Linux 原生桌面未实测，四目标构建已通过；本次未重复执行系统代理接管和真实付费。通知已读仅本机，不与网站已读互通；最终文档单独提交，不再构建或部署。证据保存在本机 `/tmp/capybara-notifications-20261026/`，不把账号或分享码写入仓库。

## 2026-10-26：卡皮巴拉系统通知

用户要求增加通知铃铛、同步网页版系统通知。核对官网与现有 `/api/v1/notices` 同读公开 `v2_notice`，复用该接口；新增原生独立请求，不带账号凭据、不占用账号/节点锁。铃铛和分页详情支持本页已读、五分钟/聚焦/打开刷新；内容指纹变化恢复未读，已读保存在本机。Markdown/HTML 先清理再显示，图片和 HTTP(S) 链接由用户显式打开系统浏览器。取舍见[通知决定](./.agents/notes/implemented/feature/2026-10-26-capybara-notifications.md)。

- 合并工作树前端 50 项、脚本 16 项、Rust 23 项通过，已有人工钥匙串测试跳过 1 项；类型/Vite 构建通过。通知后端回归 1 项 / 10 断言覆盖隐藏公告和分页；新增生产依赖审计无已知漏洞。
- 通知独立暂存快照复核：前端 44 项、脚本 16 项、Rust 22 项通过（1 项人工钥匙串测试跳过），类型/Vite 构建通过；此快照不包含邀请或分流。
- CUA 模拟数据验收明暗主题、760×620、正文内部滚动、已读重载、空态、错误重试及 Esc 关闭。正式公开接口当前 total=0，未发布测试公告；安装版验证和发布结果稍后单独记录。
- 用户明确选择通知和邀请先发布、分流后续发布；保留分流及香港入口/TUN 工作树，选择性提交本次内容。此提交通知实现时尚未发布安装包或更新官网分发；随后已随 0.1.2 完成，原生公开公告读取/刷新与发布分发终态见上节。

## 2026-10-26：卡皮巴拉授权页自动关闭

用户要求网页授权完成后自动关闭。原 `desktop-login.js` 仅显示“此页面可以关闭”，没有执行关闭；修改为批准 API 明确返回 true 后调用 window.close，网页关闭与原生秘密轮询解耦。会话返回标记清理失败不应把已提交的批准伪装为失败；关闭抛错或受浏览器历史限制时保留“授权完成”的提示，不重新批准。登录/注册使用 replace 减少临时页面历史；显式账号确认、拒绝/过期行为及一次兑换协议保持。取舍更新到[既有授权决定](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)，不新增协议或自定义 URL scheme。

- 本地网页测试 14 项通过，覆盖响应未返回不关闭、成功关闭、关闭受限/抛错、存储清理失败、服务失败/过期/取消和账号切换；JavaScript 语法通过。
- PHP 8.2.33 授权与真实 SQLite 并发回归 9 项 / 110 断言通过，客户端关闭网页后仍可按原协议兑换一次。
- Chrome 隔离回环页面验收：新标签批准后消失，已存在导航历史的页保留成功提示；不将浏览器受限场景报告为保证关闭。正式站 Chrome 新标签页已实测点击“授权并返回客户端”后自动关闭；测试请求已取消，未调用令牌兑换、未新增设备登录，未改变现有客户端会话。
- 授权脚本资源版本更新为 v3，防止旧缓存。仅官网资源/测试更新，现有 0.1.1 安装包不变；沿用 Xboard 双架构镜像发布，不新造桌面 Release。实现提交 d01331a 已推送 master，README / progress-log 已按该 SHA 从 GitHub 回读一致；香港入口/TUN 未提交内容保持原样。

- [官网专项检查 40265495267](https://github.com/nanashiwang/Xboard/actions/runs/40265495267)、笔记、探针及[双架构镜像 40265495219](https://github.com/nanashiwang/Xboard/actions/runs/40265495219)均 success。测试文件路径触发的桌面打包 40265495209 主动取消；本次无需重发未改动的安装包，网页测试由官网专项 CI 完整执行。
- [生产部署 40265880289](https://github.com/nanashiwang/Xboard/actions/runs/40265880289) success；在线数据库备份 `/root/xboard-backups/deploy/before-deploy-elc6nxa1.sqlite` 验证通过，无待执行迁移，容器 Healthy，实际运行 `d01331a9cf48dd0ad3c166a91b09305ed9270ee0`。主备域 `/desktop/login` 均引用 v3，脚本字节与提交一致；摘要 `6321a9bf790fed09c47ef0aa2ef7832b55c2722aacd06c47692b0b3d760ba853`。
- 本地到公网验收有 TLS 超时和现有代理的 CONNECT 503；主站临时请求重试后成功发起，Chrome 批准后自动关闭；辅助 context 查询失败未作为批准证据，后续取消接口成功。备用域资源经现有代理重新读取成功。关闭结果与网络异常分开记录，不重放令牌兑换。上线记录使用独立文档提交，不再次构建/部署。

## 2026-10-26：卡皮巴拉开机自启与后台运行

用户要求增加开机自启，以及关闭窗口后挂后台。核对现状没有托盘，窗口关闭直接退出；本次使用 Tauri autostart 2.7.0 与 tray-icon，帮助设置提供系统注册开关，默认关闭，读取/切换失败不伪装成功。窗口隐藏保留运行；托盘打开、手动重开、macOS Dock 唤起同一实例；退出沿用更新保护与代理恢复。托盘创建失败时保持可见并退回原退出行为。取舍见[自启与后台决定](./.agents/notes/implemented/feature/2026-10-26-capybara-background-startup.md)。

- 本地隔离检查：前端 35 项（含 5 项启动设置成功、失败、回读、重复操作和聚焦刷新）、脚本 12 项、Rust 17 项通过；原钥匙串手动测试 1 项继续忽略。类型/Vite、cargo fmt/check/test 与 Mac App 构建/签名通过。明暗主题和 760px 窄窗口设置开关正常。
- macOS 原生：安装从 8e57c33 加本次功能构建的独立 0.1.1；旧 0.1.0 保留备份。开启生成 LaunchAgents/Capybara.plist，路径、--autostart 与 RunAtLoad 核实；launchctl 实际通过注册项启动进程，手动打开仍为同一 PID；开关跨启动保持并可移除。关闭按钮保留进程，Cmd+Q 正常退出。测试后自启恢复默认关闭，清理本次加载的测试 job；未注销系统或重启电脑。
- 验收边界：CUA 读取系统菜单栏入口超时，托盘菜单点击及已连接时关闭/退出尚待合并版原生验证；Windows/Linux 真实桌面自启尚未实测。独立构建未进行真实账号连接，不把 UI 和注册项检查当作网络验收。
- 协作：检测到节点任务同时修改 main/App/bridge，先独立导出本功能验证并选择性暂存。用户在“将卡皮巴拉头像改为蓝绿色”明确授权协调合并发布；本次只提交自启归属内容及 0.1.1 版本，节点任务随后提交节点部分并负责统一 Release、官网分发和最终原生连接验收。香港入口/TUN 脏改动保留；本任务不单独部署服务端。

合并验收补充：真实账号加载节点后，关闭保留 App/看护/Mihomo 三进程；Cmd+Q 清理进程和临时配置，重开自动恢复登录与节点。现有系统代理始终未变，自启回到关闭。统一 0.1.1 四目标 Release 与 18 附件校验通过；官网分发见节点优化记录。托盘菜单点击、开启系统代理后的关闭及其他系统原生启动尚未实测。

## 2026-10-26：卡皮巴拉节点自动加载与一键测速

用户要求登录后直接读取账号套餐节点、节点切换及时响应、增加一键测速；并明确授权与自启/关闭后台任务协调，合并发布。原因是原列表只在 connected 状态显示，select_route 还等待 12 秒外网检测及可能的账号刷新。复用现有本人配置接口和 Mihomo，未改服务端权限。

登录有效套餐后准备仅回环监听的内核，系统代理仍由连接按钮开启；独立节点状态锁避开账号 HTTP 阻塞，切换内核确认后回写，前端即时显示处理中并用 revision 拒绝旧轮询覆盖。断开保留列表，注销/失效/退出/更新停止核心并清理。延迟用固定 HTTPS 204 目标，单项五秒、四并发、跨选择组去重、逐项返回；无带宽推算，旧配置/注销后丢弃旧结果。[决策](./.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)关联并更新首页及架构笔记。

本地：前端 38 项、脚本 12 项、Rust 19 项通过，既有钥匙串手动测试跳过 1 项；新增真实 bundled Mihomo 回环 HTTP 204 延迟测试、非法节点拒绝、控制器鉴权、四并发/增量/注销取消和前端旧响应/失败回退。CUA 模拟确认未连接预选与测速、连接/断开保留、超时呈现、明暗与 760px 无横向溢出；合并 Mac app 构建和签名检查通过。后续真实账号、提交、四目标构建/Release、官网同步与远端文档回读结果分别见下文，预览和本地构建不替代上线验收。

原生合并版：用户网页登录授权后，未连接状态自动加载 17 个节点与分流选项；一次测速逐项显示真实毫秒和超时，控制器 17 项存在测量历史。点击日本节点到 CUA 观察选中约 446ms（含界面工具开销），控制器选择一致；显式经本地核心的 HTTPS generate_204 返回 204，约 1866ms。关闭后 App/看护/Mihomo 三进程保留；Cmd+Q 后三进程、runtime.yaml 与代理恢复日志全部清理；重开无需再次授权即可恢复登录与列表。系统代理全过程与测试前逐字节一致，自启仍关闭。未接管已有系统代理，因此开启系统代理后的关闭保留、托盘菜单点击及 Windows/Linux 真机尚未验证。

发布：自启 b888bda、节点 651abfa 已推送 master，根 README/progress 在各自精确 SHA 远端回读一致。0.1.1 正式 Release 使用 651abfa；run 40261005420 首轮 Intel DMG 制作失败，停止未完成轮次后只重跑未完成目标，第二轮四平台和 publish 全部成功。18 附件状态及 SHA256、四目标签名与索引、源码压缩包对照提交全部通过；本地完整下载核验 11 个小文件/源码，其余大包由 GitHub 摘要和发布步骤签名检查覆盖。下载页 13 项/131 断言、分发/文章同步 8 项通过。随后同步官网 12 个文件（索引最后）、正式下载页和文章 5；最终结果见下方生产终态。

生产终态：分发提交 8d39e2c 已 push master，并按该 SHA 回读 README/progress 一致。Docker Build 40263316054 成功；sync-downloads 40263343777 完整下载校验 12 文件，更新索引最后发布。主域名 taige.us 与备用 board.taige.us 的在线索引均与 Release 字节一致（0.1.1、四目标签名），五种安装包 Range 均为 206/128 字节且总大小正确。sync-download-guide 40263568820 仅更新文章 5，备份 knowledge-before-client-guides-1792984835-3077653.json；部署 40263643062 先备份 before-deploy-izxnjxwq.sqlite，再启动 8d39e2c，容器 Healthy 且实际 revision 一致。CUA 正式下载页显示 0.1.1/正式版与正确的五种包链接；新版源已可供旧客户端每六小时发现。

## 2026-10-26：卡皮巴拉山水首页与节点入口合并

用户提供蓝色山水、大幅旅行水豚、大连接按钮及右侧节点列表的参考图，并确认“保留首页节点列表，去掉独立线路页”。核对现有能力后，复用 snapshot.routes、select_route、连接资格与 check_connection；未新增测速、带宽采样或模式控制。首页用真实连接状态、当前节点、规则分流说明、套餐流量与同步时间替代参考图中的虚构示例指标；搜索和地区筛选基于真实节点名称，所有分流组仍可选择。套餐、账户、帮助、注册和更新入口保留。

内置 Imagegen 根据用户参考图及原官网插画生成独立无文字 PNG，资产随客户端分发；UI 全部由 React 绘制，未改网站图片、桌面图标、账号与支付接口。理由和备选见[首页决定](./.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)，来源与提示词见[品牌说明](./desktop/capybara/BRAND.md#山水首页插画2026-10-26)。

本地前端 29 项（新增首页 4 项）通过，覆盖多分流组正确参数、搜索/筛选、断开时隐藏残留节点、连接资格与忙碌互斥、异常状态不显示成功；网页/发布脚本 12 项、Rust 15 项通过，另 1 项既有真实钥匙串手动测试跳过。类型检查和生产前端构建通过。CUA 浏览器模拟验证连接/切换日本节点、亚洲筛选、首页跳转并聚焦节点搜索、暗色、760×620 无横向溢出；耗尽状态提示可见并禁用连接。模拟数据不代替真实系统代理验收。

版本统一为 alpha.11，提交 `328466f` 已推送 master。[四目标构建与发布 40215190458](https://github.com/nanashiwang/Xboard/actions/runs/40215190458) 全部 success，[alpha.11 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.11) 的 18 附件均 uploaded；全部摘要清单与 GitHub digest 一致、四目标签名与索引一致且 CI 验签通过，源码中的首页组件、CSS、插画和入口与提交精确匹配。11 个源码/小附件完整下载核对；其他大包以 GitHub digest 与 CI 验签覆盖。三个 TLS 连接超时经限定重试后完成。

本地 macOS App 打包完成，版本 0.1.0-alpha.11，codesign --verify --deep --strict 通过；尝试原生界面验收时工具报告 Mac 锁屏且无法自动解锁，已请求用户手动解锁。首次锁屏验收未替换 /Applications 中的应用，也未执行真实连接/切换节点；当时页面截图是带明确提示的开发模拟预览。328466f 的 README/progress 已从 GitHub 按提交回读一致，本收尾记录提交后继续回读。无后端改动、无需生产部署；官网静态下载和更新源没有自动随 GitHub Release 同步。保留并行登录弹窗提交与香港入口/TUN 脏改动，不混入本轮提交。

用户回复“已解锁”后，确认 alpha.10 为已登录但未连接状态，经 Cmd+Q 正常退出、进程退出核对和旧包保留，替换 /Applications/Capybara.app 为 alpha.11。版本与 codesign --verify --deep --strict 通过。CUA 原生窗口确认蓝色山水首页、连接按钮、侧栏无独立线路入口、右侧节点列表，以及点击当前节点卡后聚焦搜索框；已保存无模拟标记的原生截图并停留首页。新版因临时签名构建的凭据隔离显示未登录，未读取旧凭据、未执行真实连接/切换节点或购买。

套餐目录原生三次请求返回 NETWORK_TIMEOUT；只读直连 GET 一次 HTTP 200、OK、5 个套餐，另一次 curl 在 TLS 握手超时（HTTP 000），并确认此轮 account.rs/store.rs 无改动。只记录当前网络超时，不将原生套餐读取或支付全流程记为通过；系统代理配置未修改。此轮更新安装结果与网络边界说明，文档推送后按提交回读。

## 2026-10-26：卡皮巴拉登录弹窗简化

用户要求去掉截图中底部“取消”按钮。核对 `App.tsx`，它与右上角关闭重复调用 `cancel_browser_login`；仅移除底部入口，保留右上角关闭与 Esc、忙碌状态保护和服务端取消。账号登录、注册、重开与授权返回不变，属于机械界面调整，更新[现有授权笔记](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)，不新增决定。

- 版本：`0.1.0-alpha.10`；已有取消回归改由右上角按钮触发。
- 本地：前端 25 项、网页授权 10 项、发布校验 2 项及 TypeScript/Vite 构建通过；工作流笔记校验与差异空白检查通过。macOS App 构建、版本与 ad-hoc 签名校验通过。
- 界面：真实浏览器预览确认登录及注册弹窗没有底部取消按钮；右上角关闭和 Esc 正常返回首页。
- 交付：实现提交 `ef79147` 已推送 `origin/master`；[四目标构建与发布](https://github.com/nanashiwang/Xboard/actions/runs/40211521366) 全部成功，[alpha.10 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.10) 的 18 附件均已上传，摘要清单与 GitHub SHA-256 一致，11 个清单/签名/索引/源码附件完整下载并核验，更新签名与索引一致，CI 对四目标安装负载验签通过；标签和源码对应实现提交。同 SHA 的普通 push 重复构建已取消，状态读取曾遇 TLS 超时，重试成功。
- 本机：用户确认立即更新后正常退出旧版，保留 alpha.9 备份；安装 alpha.10、签名与启动通过，原生登录等待页只有右上角关闭入口，随后实际授权登录成功，恢复原“美国01｜2×｜家宽”连接并显示连通检测通过。没有退出账号后重复测试或重置本机数据。
- 文档与边界：实现提交的 README / progress 已按精确 SHA 从 GitHub 回读一致；本次只选择性暂存本任务内容，保留原香港入口/TUN 相关未提交改动。仅客户端改动，本轮未部署网站或更新官网分发源。

## 2026-10-25：卡皮巴拉客户端注册账号

用户要求客户端支持注册账号。核对官网已有 `passport/auth/register`、邮箱验证码/邀请码/注册关闭等策略及注册后官网会话，客户端已有固定外链但没有可见注册入口或授权返回。alpha.9 在未登录首页与登录等待页增加“注册账号”，复用同一授权流程，只增加固定 `flow=register` 意图；新账号注册成功后回授权页明确确认。官网已有账号时展示当前账号，不强制退出或静默批准；登录等待切换注册会取消旧请求，重试保留注册意图，五分钟过期后可用已注册账号重新登录。取舍更新到[既有浏览器授权笔记](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)。

前端 25 项、网页授权 10 项、发布校验 2 项、Rust 15 项通过（原真实钥匙串手动测试继续默认忽略）。Docker PHP 8.2 在 SQLite 内存库运行 Desktop API 57 项 / 524 断言通过，新增注册账号 → 官网会话授权 → 一次性客户端令牌兑换验证，新账号无套餐也能登录。类型检查、生产前端与本机 App 构建通过；最终安装使用独立提交快照，避免混入并行套餐文案。CUA 浏览器检查首页注册入口、等待/取消、暗色和 760px 窄窗口；独立 SQLite 预览实际从注册意图跳到官网注册表单，未创建真实用户账号或读取用户密码。预览最初绝对数据库路径被配置拼接导致启动失败，改用容器独立 storage 临时库后成功。

本次前后端契约保持原接口与迁移，官网需同步授权页面 JS 和模板。代码 `1c6039454285881e665089db7686b216f2555be3` 已中文提交并推送 master，README/progress-log 按 SHA 从 GitHub 回读一致；官网分发索引本轮未改。保留香港入口/TUN 及并行套餐显示文案的归属，不纳入本轮提交。

### 注册功能发布与上线验收（2026-10-26）

- [四目标构建与发布 40208628482](https://github.com/nanashiwang/Xboard/actions/runs/40208628482)全部 success；[alpha.9 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.9) 标签指向完整提交 `1c6039454285881e665089db7686b216f2555be3`。18 附件均 uploaded，全部 GitHub SHA-256 与平台/总清单匹配；四目标更新索引签名与附件一致，发布 CI 验证包体签名。11 份清单、签名、索引和源码全量下载/摘要通过，源码中的注册前端、原生、网页脚本与提交一致；不将服务端摘要/CI 验签表述为全部安装包均本地全量下载。下载有 TLS/时限重试，最终成功；重复 push 桌面构建主动取消。
- [网站 CI 40208566703](https://github.com/nanashiwang/Xboard/actions/runs/40208566703)、笔记检查及[双架构镜像 40208566696](https://github.com/nanashiwang/Xboard/actions/runs/40208566696)成功。[生产部署 40209180388](https://github.com/nanashiwang/Xboard/actions/runs/40209180388)于 2026-10-25 23:55:57 完成，数据库在线备份 `/root/xboard-backups/deploy/before-deploy-0upn3ljx.sqlite` 校验通过、Nothing to migrate、容器 Healthy，运行 revision 完整匹配 1c60394。主备域授权页面均含注册按钮；实际加载的 `desktop-login.js?v=2` 与提交一致。备用域无版本参数旧资源仍有缓存，实际页面 v2 地址已验证更新，不混淆两者。
- 从提交独立导出桌面源码构建 App，通过 codesign 深度校验；正常关闭未登录/未连接的 alpha.8 后备份并安装 alpha.9。备份 `/tmp/capybara-register/Capybara-alpha8-backup.app`；真实原生窗口确认版本和注册按钮。点击注册实际打开默认 Chrome，已有官网会话时展示账号保护提示；独立未登录浏览器用同一请求自动进入正式 `/#/register`，显示邮箱验证码、密码确认、邀请码等原有字段。未在生产发送验证码或创建测试用户，注册后的账号授权/一次性兑换由隔离数据库及网页脚本测试验证。验证请求已取消，测试标签页/本地预览容器已清理，客户端保留首页；未操作支付或代理连接。
- 最终记录经本地回读、链接、笔记门禁与差异检查，以独立中文 `[skip ci]` 提交推送并按提交 SHA 从 GitHub 回读 README/progress-log。既有香港入口/TUN 内容继续保留。

## 2026-10-25：卡皮巴拉客户端套餐购买

- 用户反馈：将截图中的“我的账户”入口改成“套餐”，用户可直接在此购买。
- 方案：新增本地套餐/周期/优惠码/订单界面，左下角保留账户。Desktop 目录和订单接口复用网站 PlanService、OrderService 与既有支付/取消流程；公开浏览，购买要求客户端令牌、设备绑定与正常账户；仅返回必要字段。
- 金额以服务器为准：余额/折扣/原套餐折抵、支付手续费、零元开通；待支付订单可恢复，浏览器付款和二维码均支持，只有服务器已开通才刷新权益。原生只打开服务器返回的 HTTP(S) 支付链接，不执行支付 HTML；网络异常不自动重试写请求。
- 检查：Desktop API 56 项 / 512 断言（含新增购买 8 项 / 69 断言）、前端 23 项、网页/发布脚本 9 项、Rust 15 项（另 1 项原生钥匙串手动测试跳过）及前端构建通过；生产依赖 npm audit 为 0 漏洞。浏览器模拟数据验收：游客目录、周期切换、创建订单、二维码、760×620 无横向溢出、明暗主题与错误/空列表。模拟数据不进入生产构建。
- 决策：[客户端套餐购买](./.agents/notes/implemented/feature/2026-10-25-capybara-store.md)。服务端新增接口无额外表迁移；alpha.6 登录迁移仍为前置条件。服务器上线、真实用户付款、官网更新源与本机安装另验，不把公开目录或浏览器返回当作支付成功。
- 提交：`d4cbfd1`（购买功能）、`5d161e6`（会话变化修复）已推送 master。保留并行香港入口、Clash 排查与注册入口改动，未混入本次提交。

- 现场验收：本机 alpha.8 已安装并通过 codesign；原生窗口读取正式 5 个套餐并展示真实周期/价格；公开目录 HTTP 200，未登录商店 HTTP 401。真实扣款未执行。
- 正式上线：用户明确授权“一并上线套餐购买接口”。镜像构建 [40206266559](https://github.com/nanashiwang/Xboard/actions/runs/40206266559) 成功；[部署 40206794983](https://github.com/nanashiwang/Xboard/actions/runs/40206794983) 在 SQLite 一致性备份通过后更新，容器 Healthy，运行 revision `5d161e6674c15b6f56948fdfa8b41f4b605fc0ee`。
- [alpha.8 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.8) 四目标与发布均 success；18 附件 uploaded、GitHub SHA-256 与全部摘要清单一致，四目标签名与更新索引一致且 CI 验签通过。12 个附件（含源码和 Apple Silicon 更新包）本地完整下载校验；其他大包以 GitHub digest 与 CI 验签验证，不声称全量本地下载。README/progress 已按提交回读，最终补充记录另推送回读。
- 正式数据发现 `device_limit` 实为同时在线 IP 数，现已修正界面名称，并清理套餐说明中的 Markdown 标记；属于展示修正，不改变后台额度。该修正提交 `b765162` 已推送 master，并包含于后续 `1c60394` 的 [alpha.9 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.9)，已发布 alpha.8 保持不可变。官网静态下载副本和更新源尚未同步本版。
- 2026-10-26 收尾复验：alpha.9 [四目标构建与发布 40208628482](https://github.com/nanashiwang/Xboard/actions/runs/40208628482) 全部 success，18 附件 uploaded；全部清单与 GitHub digest 一致、四个更新签名与索引一致，源码中的套餐页和格式化逻辑与 `1c60394` 精确相同。11 个源码/小附件已完整下载核对，其他大包依据 GitHub digest 与 CI 验签；一次 TLS 超时重试后通过。
- 原生 alpha.9 正式界面已复核：五个真实套餐、同时在线 IP 文案、无 Markdown 标记，轻量版月/季/半年/年价格分别为 9.90/27/50/96 元；仅查看和选择周期，未创建订单或扣款。购买前端 8 项回归及生产构建再次通过，笔记校验通过。
- 后续注册更新的 [部署 40209180388](https://github.com/nanashiwang/Xboard/actions/runs/40209180388) 保留本次购买接口，一致性备份后实际运行 `1c6039454285881e665089db7686b216f2555be3`、容器 Healthy；部署后正式目录仍返回 OK / 5 个套餐。`b765162` 的 README/progress 已从 GitHub 按提交回读一致；本收尾记录提交后另做相同回读。

## 2026-10-25：修复账号登录提示服务端不支持

用户点击“账号登录”仍见“账户服务尚未支持浏览器登录”。实际请求 `POST https://taige.us/api/v1/auth/browser/start` 返回 HTTP 404；[生产只读检查](https://github.com/nanashiwang/Xboard/actions/runs/40205367436)确认运行镜像仍为 `8ecbd733c3abd5ca6d8966fe128a56fbbd2fc67d`，而 alpha.7 对应的 `e278451f5643b398de86e5094d3d99d7e5ee4456` 镜像已构建成功。问题是桌面发布后服务端未上线，不是账号密码错误。用户本次要求解决实际登录失败，按此范围准备部署已实现的浏览器授权接口及新增授权表，既有客户端无需改协议或重装。

复用 Production Deploy 并校对完整镜像 revision。新增部署前 SQLite 在线快照（包含 WAL）、0600 文件权限和完整性检查；失败阻止后续迁移与重启。本地两项备份测试、18 项管理脚本测试、7 项网页授权回归、actionlint、笔记与差异检查通过；[管理脚本 CI 40205792787](https://github.com/nanashiwang/Xboard/actions/runs/40205792787) 40 项通过。代码 `cfd33e05b89e48aeb793b6dc313f0171c6e97018` 已中文提交推送 master，README/progress-log 从 GitHub 按 SHA 回读一致。首次 push 出现 TLS 错误，HTTP/1.1 重试成功。该提交使用 `[skip ci]` 避免为运维文件重复构建应用，检查工作流单独触发并验证成功。见[浏览器授权决定](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)。

[生产部署 40205891305](https://github.com/nanashiwang/Xboard/actions/runs/40205891305) 于北京时间 23:14:39 成功：在线快照 `/root/xboard-backups/deploy/before-deploy-dc81itwc.sqlite` 完整性通过；`2026_10_25_000001_create_client_browser_logins` 迁移 DONE；运行镜像完整 revision 为 `e278451f5643b398de86e5094d3d99d7e5ee4456`、容器 Healthy。派发时并行商城提交已将工作流 ref 推进到 d4cbfd1，已核对部署脚本无差异；部署输入及运行检查固定 e278451，实际未带入商城功能。

主域 `taige.us` 与备用域 `board.taige.us` 均完成 start/context/pending/cancel、未登录批准拒绝（401）和取消后轮询拒绝（410）；探测未批准账号且已取消请求，不发放真实账号令牌。两域授权页、主题返回桥接和三个静态资源与 e278451 匹配；备用域 CSS 首次 TLS 超时，限定 GET 重试后通过。通过 CUA 点击本机 alpha.7 的“账号登录”，实际打开 Chrome `/desktop/login`，不再显示原来的 404 文案；当前 Chrome 未登录官网，点击“登录官网并继续”进入现有登录页，并留给用户完成登录。随后用户确认“已授权，客户端已登录”。CUA 复核 alpha.7 首页已出现账户入口、流量数据与“一键连接”；保持未连接状态正常 Cmd+Q 退出，确认应用已不运行，再重新启动，账号与流量自动恢复，没有再次输入密码或出现钥匙串弹窗。此次重启验收针对同一 alpha.7 二进制；不扩展为跨版本凭据迁移、系统钥匙串被锁定或三平台真机验证。

本轮没有修改客户端协议或重发安装包，沿用 [alpha.7 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.7)；官网分发索引未改。最终验收记录独立中文提交并回读，不纳入香港入口未提交内容。

## 2026-10-25：账号登录入口名称调整

用户要求将“浏览器登录”改名为“账号登录”，功能不变。仅修改 App.tsx 的未登录主按钮文案（两处共用），继续调用 `begin_browser_login`，不改原生鉴权、网页授权、接口、凭据库或生产服务。版本按现有发布规范同步为 alpha.7；机械文案修改不新建决定，原[浏览器授权决定](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)同步入口名称。

前端 15 项、网页授权 7 项、发布校验 2 项、Rust 13 项通过，类型检查、生产前端、本机 App 构建与笔记门禁通过。备份 alpha.6 后已安装 alpha.7，codesign 深度校验和原生窗口确认版本及首页两处“账号登录”按钮；正常退出后仍有未登录且无连接工作进程的残留进程，精确 SIGTERM 退出再替换。[发布构建 40202840022](https://github.com/nanashiwang/Xboard/actions/runs/40202840022) 四个目标与 publish 全部 success，[alpha.7 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.7) 指向 `e278451f5643b398de86e5094d3d99d7e5ee4456`；18 个附件均 uploaded，GitHub 服务端 SHA-256 与总/平台摘要清单逐项一致，四目标索引签名与签名附件一致，发布 CI 完成四个包体验签；源码与提交匹配。另有 16 个附件完成本地全量下载/摘要检查，Intel DMG 与 Linux AppImage 因网络慢停止额外全量下载，保留服务端摘要及 CI 验签证据，不声称 18 个均在本地完成全量验证。重复 push 桌面构建主动取消，笔记检查及 Docker 构建成功；本轮没有生产部署或官网分发更新。代码提交后 README/progress-log 已按 SHA 回读逐字节一致；本段验收以独立中文 `[skip ci]` 文档提交推送并回读。本轮不将名称修改当作服务端部署授权；alpha.6 所需生产接口迁移仍待确认。仅提交本轮改动，既有香港入口/TUN 内容保持原归属。

## 2026-10-25：卡皮巴拉蓝绿色桌面图标

用户明确指出桌面应用头像仍呈灰色，希望采用蓝色或蓝绿色。开始检查时本机仍为 alpha.1，随后并行钥匙串修复任务已安装 alpha.4；新版源图虽然为蓝色，Finder 实际仍把透明圆角图缩小放在灰色底板上，因此更新应用本身不足以解决灰框。

- 内置 ImageGen 保留水豚身份、蓝围巾、盾牌锁扣及地球元素，改为蓝绿色背景铺满不透明正方形；实际 PNG 1254 × 1254、无 alpha 通道。使用既有 Tauri icon 命令重建 17 个 ICNS/ICO/PNG，侧栏移除针对旧透明边距的额外放大；独立 Finder 应用预览已目视确认灰框消失。
- 沿用现有图标流水线，不改系统外观或引入新工具链；属于样式素材调整，不新建决策笔记。素材来源、Apple 指导与完整提示词见 [BRAND](./desktop/capybara/BRAND.md)，原有应用边界继续见[桌面架构](./.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)。
- 版本同步为 0.1.0-alpha.5，包含已提交 alpha.4 的钥匙串修复。本地前端 14 项与发布校验 2 项、类型检查和生产前端构建通过；21 篇笔记与差异空白检查通过。macOS App/DMG 构建与 codesign 深度校验通过；已备份 alpha.4 并安装 alpha.5，启动版本与图标摘要匹配，Finder 中实际图标无灰框，深浅主题头像可见。前台重新打开后首页水豚正常；系统代理与替换前一致。旧窗口正常退出操作未结束进程，确认未登录、无连接工作进程后使用 SIGTERM 退出再替换；没有操作真实账号登录。四目标 Actions 与 Release 后续记录；没有把本机安装当作发布成功。
- 本轮不部署网站、不更新官网静态分发索引，不将本机样式验证当作代理、真实账号或三系统业务验收；既有香港入口/TUN 记录保持原归属。GitHub 附件首次下载 TLS 握手超时，主站同一 alpha.3 归档重试成功并通过摘要，但发现本机已更新 alpha.4 后未安装旧包。

代码 `1792b019627a9e0ab6725b9dbc751a029b462f65` 已中文提交并推送 master，README/progress-log 按该 SHA 从 GitHub 回读且逐字节一致。[发布构建 40181599657](https://github.com/nanashiwang/Xboard/actions/runs/40181599657) 的四个目标及 publish 全部 success；[alpha.5 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.5) 指向该提交，5 个安装包、2 个 macOS 更新归档、4 个签名、源码、4 份平台摘要、总摘要和更新索引共 18 个附件均完整下载，大小与 SHA-256 同时匹配 GitHub 元数据和总清单。四目标包体/可信注释及索引签名验证通过；源码中的图标、CSS 和版本文件、两架构 macOS 更新包里的 ICNS 均与提交一致。重复 push 桌面构建已取消，笔记检查和 Docker 构建成功；本轮没有生产部署或更新官网索引。

最终验收记录以独立中文 `[skip ci]` 文档提交推送，并按精确 SHA 回读 README/progress-log；本机备份位于 `/tmp/capybara-blue-icon-20261025/backup/Capybara.app`，既有及并行任务的其他改动继续保留。

## 2026-10-25：卡皮巴拉浏览器登录

用户反馈本机账号登录仍提示“暂时无法连接账户服务”，随后明确要求点击客户端登录打开浏览器，复用官网已有登录状态。公开 guest 配置、空登录校验和独立 Rust 六次请求可通，但这些采样不能证明实际应用账号登录成功。采用[短时浏览器授权](./.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)，保留原钥匙串保护。

- 新增五分钟授权请求表及 start/context/approve/poll/cancel 接口；仅保留客户端秘密摘要。网页令牌留在同源浏览器，明确确认账号与设备后批准；客户端持秘密一次性兑换既有设备令牌。复用设备限额、封禁及续期轮换，拒绝 desktop 作用域令牌批准、跨账号接管、错误秘密、过期、取消和重复兑换。
- `/desktop/login` 使用独立同源脚本、无缓存/无 Referrer/禁止嵌入；未登录通过现有 `/#/login`，固定返回标记仅含公开 ID 与期限。真实浏览器以隔离测试账号完成“未登录 → 官网登录 → 自动返回 → 确认授权”；API 兑换成功且设备绑定一致，再次兑换 410，测试令牌已撤销。真实浏览器另验证已有会话直接进入确认页、取消和已消费失效状态；发现同标签页 hash 变化保留旧结果后增加重新加载与回归测试。网页脚本覆盖换账号、过期、恶意返回地址和不自动批准。
- 原生端网络等待不持运行时互斥锁，可取消/重开；过期或失败可重试，取消后迟到令牌尽力撤销。主 UI 移除密码输入，系统钥匙串仅保存续期令牌，后台仍静默。网络错误按超时、连接、系统拒绝分类，不显示原始请求/令牌。没有将浏览器授权等同于已修复所有原生网络路径。
- 本地 PHP 8.2 Desktop 48 项 / 443 断言，前端 15 项、网页脚本 7 项、发布签名 2 项、Rust 13 项通过（真实钥匙串测试默认忽略，本轮沿用 alpha.4 单独验收）。前端类型/生产构建、Rust 格式、App/DMG 构建通过。浏览器和 PHP 使用隔离本地 SQLite 与虚构测试账号，没有读取真实账号密码。首次预览数据库路径修正后重建隔离实例，最终测试显式指定 `DB_DATABASE=:memory:`。
- 版本为 alpha.6，包含已发布 alpha.5 图标；后端须执行新增表迁移，生产部署与官网分发独立于 Release。目前尚未部署；真实用户登录、重启恢复和 Windows/Linux 真机仍待验收。代码与发布终态随后回读补记，既有香港入口/TUN 内容不纳入本次提交。

代码 `5cc614e516cfc8ca6fa802f81ef0f594298a3c48` 已中文提交推送 master，README/progress-log 按 SHA 从 GitHub 回读逐字节一致。[网站 CI](https://github.com/nanashiwang/Xboard/actions/runs/40184160704)、[Docker 双架构构建](https://github.com/nanashiwang/Xboard/actions/runs/40184160706)、邮件/订单/节点/笔记检查均 success。[桌面发布 40184211269](https://github.com/nanashiwang/Xboard/actions/runs/40184211269) 四目标及 publish 全部 success，[alpha.6 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.6) 指向该代码提交；18 附件全部完整下载，大小和 SHA-256 匹配 GitHub 元数据与各摘要清单，四目标更新签名、索引和源码中的原生/UI/网页授权文件匹配。重复 push 桌面构建主动取消。

本机复查 /Applications/Capybara.app 已为 alpha.6，其二进制 SHA-256 与最终本地构建一致，codesign 深度校验通过；点击登录实际到达生产服务，正确显示接口尚未上线（HTTP 404），不能当作真实账号登录通过。一次重复 DMG 打包失败后详细日志重跑成功，随后卸载本次 alpha.4/alpha.6 构建遗留的两个临时读写卷；保留用户已挂载的下载镜像。GitHub 下载中一次 TLS 超时经重试恢复，未降低校验要求。隔离测试浏览器和容器已关闭。

生产部署确认仍待用户回复，未执行迁移、重启面板或同步官网静态下载/更新索引；因此正式浏览器授权、真实账号复启和三系统使用验收仍未完成。最终验收文档以独立 `[skip ci]` 提交推送并按 SHA 回读，不创建额外版本。

## 2026-10-25：卡皮巴拉钥匙串重复授权修复

用户反馈打开应用需要 macOS 钥匙串密码，进一步提供截图指出重新登录仍反复读取密码。本机最初运行 /Applications/Capybara.app alpha.1，界面提示凭据库读取失败，签名为 ad-hoc、无 Team ID。第一轮仅将启动读取改为静默，试用反馈说明仍不足；进一步核对 keyring/security-framework 发现写入旧条目前同样读取旧秘密。

- macOS 启动、后台轮换与失败清理经同步互斥入口禁止钥匙串交互，按原状态恢复交互开关，不跨 await。授权失败不自动重试，显式恢复/登录/退出才允许请求系统权限。
- macOS 凭据账号由当前可执行文件 SHA-256 派生，保留固定服务名；新构建登录创建自己拥有的条目，避免覆盖旧版受限条目。相同二进制移动位置/重新启动保持同一记录；更换构建需重新登录一次网站账号。Windows/Linux 保持原条目名。旧条目不强行读取、删除或放宽 ACL；不存明文令牌。
- 前端 14 项、Rust 11 项及发布验证 2 项通过；另显式运行 1 项真实钥匙串集成，三个独立进程静默创建/读取/轮换/删除随机测试条目，通过后已清理，不读取用户令牌。测试覆盖条目身份、拒绝恢复、重复点击、轮询不请求授权、旧令牌不重用和写入失败撤销。前端类型检查、生产构建、Rust 格式通过。
- 本地首次普通 DMG 打包脚本失败；改用 Tauri 已有 --ci 参数后，最终完整修复的 App/DMG 打包成功。替换 /Applications/Capybara.app 前保留旧包，复制后 codesign 深度校验通过；真实原生窗口确认 alpha.4，启动没有钥匙串错误和授权弹窗。真实账号复启已请用户试用；Actions 和发布结果随后补记。
- `8557d1e96636b2ca7c189768d42a7b5536f82510` 已提交推送 master，README/progress-log 按 SHA 回读一致。[发布构建 40179393548](https://github.com/nanashiwang/Xboard/actions/runs/40179393548) 四目标和 publish 成功，[alpha.4 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.4) 的 18 附件全量下载并匹配 GitHub 大小/digest、平台与总摘要，四目标签名及源码提交匹配。重复 push 构建主动取消，笔记与 Docker 构建通过。官网生产下载页与索引本轮未部署；用户真实登录后反馈网络错误，不能宣称账号登录和复启已验收。后续本机图标任务安装 alpha.5，保留该更新。

取舍见[修复决定](./.agents/notes/implemented/bug-fix/2026-10-25-capybara-keychain-prompts.md)。仅提交本轮内容，原 TUN 与香港入口未提交记录保持原样。

## 2026-10-24：卡皮巴拉六小时检查更新

用户要求应用每 6 小时自动检查更新，并由用户确认安装。新增独立原生调度，`update-check.json` 保存上次检查时间，重启延续周期、休眠补查，帮助页可手动检查。检查失败等待下一周期，允许手动重试；不会反复弹错。更新提醒展示版本与说明，稍后不下载，确认后才下载验签；安装前恢复代理并阻止新连接。Linux DEB 确认后打开官网下载页，Windows/macOS/AppImage 使用签名更新。旧 alpha.1/alpha.2 需手动安装本版一次。

- 版本准备为 `0.1.0-alpha.3`；复用 Tauri updater 与既有四目标发布工作流。更新私钥只保存在受限本机目录和仓库 Secret；PR 不读密钥。发布前校验四目标包体/可信注释签名，生成官网静态索引；各版本附件验证完成后才原子替换索引。
- 本地前端 11、Rust 8、发布校验 2 项测试通过；生产前端构建、cargo fmt、actionlint、git diff 检查通过。macOS App/DMG 与更新 tar.gz 已构建，实际更新包签名通过发布验证器。浏览器验证浅色 1180×780、深色 760×620、稍后、手动检查、模拟失败重试；没有触发用户正在使用的原生应用安装或改动其代理。
- 本地验证不代表 Windows/Linux 真机升级、发行者签名或 macOS 公证。四目标 Actions、Release 资产、网站更新索引和官网新版下载入口在此记录时尚未完成，后续追加实际结果。

代码提交 `b9eae163eb1db3a848783096df1dddfb1b11bebd` 已推送 master；README/progress-log 按精确 SHA 从 GitHub 回读一致。[发布构建 39988361814](https://github.com/nanashiwang/Xboard/actions/runs/39988361814) 四目标与 publish 全部 success，已发布 [0.1.0-alpha.3](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.3)。18 个附件全部 downloaded，大小及 SHA-256 与 GitHub 元数据和总清单一致；四目标包体验签通过，源码 ZIP 的更新模块/界面/配置与代码提交一致。重复 push 桌面构建主动取消，笔记检查与 Docker 构建成功。

官网分发清单准备为 5 个新版安装包、2 个 macOS 更新归档、4 个签名、1 个更新索引及 6 个第三方兼容包，索引最后发布。补充分发同步 4 项与教程同步 4 项回归，PHP 17 项 / 153 断言、Node 路由 5 项、Blade 编译、actionlint 和笔记检查通过；此时官网仍为 alpha.2，生产静态同步、页面上线与文章 5 更新在后续执行记录中另验。

### 正式分发与验收

- 分发提交 `8ecbd733c3abd5ca6d8966fe128a56fbbd2fc67d` 已推送 master，README/progress-log 按 SHA 从 GitHub 回读一致。[网站检查 39999445182](https://github.com/nanashiwang/Xboard/actions/runs/39999445182)、笔记/管理脚本/邮件检查及[镜像构建 39999445223](https://github.com/nanashiwang/Xboard/actions/runs/39999445223)均 success；GHCR 两架构配置的 OCI revision 实际回读并匹配完整提交。
- [静态同步 39999483209](https://github.com/nanashiwang/Xboard/actions/runs/39999483209)成功，全部附件校验后最后发布 `capybara-latest.json`。12 个新版文件（含索引）从 taige.us 完整下载，大小与 SHA-256 全部匹配；四目标签名再次验证。taige.us / board.taige.us 五安装包共 10 项 Range 均返回 206 与 1024 字节。
- [生产部署 40000758152](https://github.com/nanashiwang/Xboard/actions/runs/40000758152)于 2026-10-24 02:09（Asia/Shanghai）确认容器 Healthy、运行 revision `8ecbd73`；两域首页与下载页回读确认同版本和 alpha.3 五包入口。浏览器从正式首页下载按钮进入 `/clients`，核对 Windows/macOS/Linux 新版选项及更新说明。桌面与 390px 布局另有截图留在忽略目录 `output/playwright/capybara/update-*.png`。
- [教程同步 40001075514](https://github.com/nanashiwang/Xboard/actions/runs/40001075514)于 02:10 成功，通过文章标题/旧正文摘要检查，仅更新文章 5 的正文和时间，保留其余字段及文章；备份为 `/root/xboard-backups/knowledge/knowledge-before-client-guides-1792779022-2250821.json`。本次用受控事务和摘要验证文章写入，没有额外登录普通用户检查知识库页面。
- GitHub/主站/Registry 验收途中出现过 TLS 握手超时，重试后的完整校验成功；本机 Docker imagetools 查询挂起后停止，改用 Registry API 验证两架构。下载页首次加载期间自动化选中多个可见版本标签，改用平台区域定位后复验；不把网络采样或构建成功解释为三系统真实升级全通过。未替换用户当前正在使用的本机应用或代理连接。

方案见[更新决定](./.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)。保留既有 TUN 与香港入口未提交内容，提交时仅纳入本轮变更。

## 2026-10-23：移除官网首页语言标识

用户要求去掉首页右上角“简体中文”区域。核对后该区域仅是静态语言标识；已删除文字、旁边的地球图标及专属 CSS，顶部登录、注册与手机菜单继续沿用已有实现。属于机械展示调整，不新建决策笔记；同步[首页决定](./.agents/notes/implemented/feature/2026-10-23-capybara-website-home.md)。

PHP 首页/下载 17 项、153 断言和 Blade 编译通过，19 篇笔记与差异检查通过。真实 Laravel 页面验证 1536px / 390px 没有语言元素或横向溢出、登录/注册显示符合断点、手机菜单可展开；桌面截图已回看。旧预览实例数据库锁和模板缓存影响初验，改用独立临时 SQLite 预览复验通过。未增加只验证静态删除的重复测试。代码 `6eb3c2f7c3d92a45fac6cf8920af1bc7a84531fb` 已推送 master，[首页 CI](https://github.com/nanashiwang/Xboard/actions/runs/39943048586)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39943048442)和[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/39943048487)全部 success；两个架构 OCI revision 均已回读匹配。[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39943939718)于北京时间 **19:08:56** 成功，容器 Healthy、运行 revision 匹配，日志 Nothing to migrate。

主站和备用域名首页均返回 200，版本 `20261023-6eb3c2f`，HTML 均无语言标识、保留登录/注册链接；主站 CSS 与提交逐字节一致。正式浏览器 1536px / 390px 确认标识不存在、无横向溢出、手机菜单可开关，截图已回看。备用域名首轮 TLS 连接超时，单独重试通过，不将有限复验表述为全网稳定性保证。

README/progress-log 已按代码 SHA 从 GitHub 回读一致；最终验收记录用独立中文 `[skip ci]` 提交推送后再次回读。网站沿用 GHCR，不创建独立网站 Release，不重发桌面安装包；已有未提交内容保留。

## 2026-10-23：官网下载接入卡皮巴拉

用户指出官网“下载客户端”应下载我们开发的软件。现场请求 `https://taige.us/clients` 返回 200，但桌面卡片仍是 Clash Verge Rev 2.4.7；既有卡皮巴拉 0.1.0-alpha.2 的五个安装包已发布且摘要可核对。

- 保留首页及用户中心的 `/clients` 入口；Windows/macOS/Linux 默认卡皮巴拉，明确测试版与架构。Android/iOS 仍使用第三方方案，原 Clash 四包移至独立兼容入口，旧安装包链接保留。
- 自有客户端使用 `account` 流程，安装后直接登录，不请求个人订阅；第三方 `subscription` 保留资格检查与导入。同步首页三步说明、FAQ、下载教程；页面使用品牌水豚和蓝色主题。
- 下载清单固定五个既有 Release 安装包的大小、SHA-256 和官方 URL。本地已逐包核对文件与 GitHub 元数据。Production Deploy 增加独立 `sync-downloads`，先同步校验静态包再部署页面；`sync-download-guide` 只处理文章 5，校验原文哈希并备份，拒绝覆盖后台新编辑。
- PHP 8.2.33 下首页/下载 **17 项测试、153 断言通过**；首页 Node 5 项、教程同步 Python 4 项、Blade 编译、JS 语法、actionlint 和笔记检查通过。初次复用旧预览环境时 SQLite 检查阻塞，已改用独立临时数据库；业务回归均在隔离环境完成。
- Playwright 实际 Laravel 页面验证各平台切换、320/390/768/1440px 无横向溢出、深浅主题；自有桌面即使存在模拟登录态也不请求导入；第三方模拟导入正常，退出后清除订阅地址与 URI。截图在忽略的本地 output/playwright；未使用客户凭据或将模拟导入当作真实代理连接。
- 本次不重发桌面二进制，沿用 [0.1.0-alpha.2 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.2)。网站按提交号构建 GHCR 镜像，无独立网站 GitHub Release。提交、CI、静态镜像和生产验收见下方记录。

### 发布与生产验收

实现提交 `41a957f1825cdb775ea429c4940abf21d05a2dd5` 已推送 `origin/master`。[首页/下载 CI](https://github.com/nanashiwang/Xboard/actions/runs/39938806864)完成 17 项 PHP / 153 断言、5 项 Node、4 项 Python 与 Blade 编译；笔记、节点、邮件及管理脚本的相关 CI 也均成功。[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/39938806681)已发布 `ghcr.io/nanashiwang/xboard:41a957f`，amd64/arm64 的 OCI revision 均逐项回读匹配完整提交。

- [静态包同步](https://github.com/nanashiwang/Xboard/actions/runs/39938885703)成功，保留旧包。5 个卡皮巴拉安装包全部从正式主域完整下载，大小、SHA-256 与 GitHub Release 一致；主站/备用域名共 10 个 Range 请求返回正确的 1024 字节及 Content-Range；公开校验清单与全部 11 包一致。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39939800928)在北京时间 **2026-10-23 18:33:22** 完成，容器 Healthy，运行 revision 为 `41a957f1825cdb775ea429c4940abf21d05a2dd5`，日志确认 Nothing to migrate。两域首页/下载/公开配置均 200，未登录个人接口均 403；页面版本 `20261023-41a957f`，下载 JS/CSS 与品牌图标逐字节匹配源码。
- 正式浏览器通过电脑首页下载入口、Windows/macOS/Linux 五包选项、手机菜单进入下载、Android 第三方登录保护及 390px 无横溢，页面无脚本异常；水豚图标完成解码后再截图验收。追加图片/Actions 查询出现过 TLS 超时或 EOF，后续请求与浏览器均成功，不能推断全网长期稳定。截图位于本机忽略目录 `output/playwright/capybara/downloads-production-*.png`。
- [下载教程同步](https://github.com/nanashiwang/Xboard/actions/runs/39940212904)于北京时间 **18:35:59** 成功：原文摘要校验通过，仅更新文章 5，备份 `/root/xboard-backups/knowledge/knowledge-before-client-guides-1792751759-2139032.json`；其他字段/文章未更改。未使用客户凭据登录知识库，文章生产证据为受保护的同步日志。
- 本地 UA 推荐覆盖 Windows/macOS/Linux/Android/iPhone/iPad 桌面 UA，未知设备列出全部选项；禁用 JS 仍可下载。代码提交的 README/progress-log 已从 GitHub 精确 SHA 回读且字节一致。最终记录以独立中文文档提交收尾，推送后再次核对，不重发桌面版本或重建应用镜像。

方案与约束见[下载分发决定](./.agents/notes/implemented/feature/2026-10-23-capybara-client-downloads.md)及[运维](./docs/zh-CN/installation/client-downloads.md)。保留既有 TUN 与香港入口未提交改动，不纳入本次提交。

## 2026-10-23：卡皮巴拉官网首页设计

用户要求官网首页参考所提供的蓝天、海岸、蓝围巾旅行水豚与木质目的地路牌设计。现有根路由加载内置 Vue 用户面板，本轮在原 Blade 入口增加公开首页，保留登录、注册、套餐、订单等既有 hash 路径及自定义主题机制，不修改支付、订阅、节点或用户身份。

- 页面提供品牌导航、风景首屏、服务概览、四项介绍、三步指南、原生 FAQ 和注册 CTA；手机采用上下布局与可用键盘关闭的折叠菜单。以真实 HTML 展示文案和按钮，参考图中的未核实数量/承诺不进入页面。
- 内置 ImageGen 从参考图生成独立风景横幅，图标复用已提交品牌资产；WebP 横幅 201,652 B / 手机 64,060 B / 图标 6,996 B。[提示词与素材说明](./public/assets/capybara-home/README.md)说明路牌为旅行装饰，可用地区以实际套餐/订阅为准。
- 无 `#/` 时服务端呈现首页并延迟面板启动；`#/` 路径启动原 umi.js 与礼品卡/下载扩展。浏览器回退初验发现 Vue 会抢先重定向到登录，现以捕获阶段的 popstate/hashchange 交接避免争用；注册往返、前进、刷新已复验。主题参数改用安全 JSON 序列化，含引号/脚本闭合文本的配置回归通过。
- 本地 PHP 8.2.33：WebsiteHomeTest + ClientDownloadTest 共 **15 项测试、91 断言通过**；Blade 模板编译、Node 语法、actionlint、差异空白与工作流笔记校验通过。新增 [Website Home Checks](./.github/workflows/website-home.yml) 在相关改动时执行回归和模板编译。
- Playwright 使用真实 Laravel + 内置 Vue 壳、独立 SQLite 与本机回环服务：320/390/768/1024/1536px 无横向溢出；手机菜单/Escape、段落锚点、FAQ、深色系统偏好及减少动画通过。旧套餐入口仍跳登录，`#/register?code=HOMEQA` 正确填入邀请码，下载页可达；主动阻断面板 JS 时显示重试/返回首页，恢复后可用；无 JS 导航和正文可读，图片失败时 CTA/正文仍存在。正常页面无控制台错误；故障模拟的网络错误为预期。
- 本地截图保存在忽略的 output/playwright/home；未用真实账号提交注册或订单，不把 UI 回归写成支付、套餐资格或生产验证。已有香港入口、TUN 与其他任务的改动保留，不混入提交。

取舍与边界见[实施笔记](./.agents/notes/implemented/feature/2026-10-23-capybara-website-home.md)。代码提交 `85009b4598ae1806dea6d96e59c82e5fb2b4ae11` 已推送 `origin/master`；[首页专项 CI](https://github.com/nanashiwang/Xboard/actions/runs/39923705833)在 PHP 8.2.35 再次完成 15 项 / 91 断言及 Blade 编译，[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39923705756)、[节点检查](https://github.com/nanashiwang/Xboard/actions/runs/39923705834)和[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39923705765)均 success。GHCR `ghcr.io/nanashiwang/xboard:85009b4` 的 linux/amd64 与 linux/arm64 manifest 及镜像配置已实际回读，两者 OCI revision 均匹配完整提交。README/progress-log 已按代码 SHA 从 GitHub 回读且逐字节一致；最终记录以独立中文 `[skip ci]` 文档提交推送，随后再次回读，不重复构建应用。网站没有独立 GitHub Release/安装包流程，沿用 GHCR 的提交号镜像版本；初次设计交付未部署；用户后续授权的执行记录见下。本轮未触发桌面客户端发布。

### 首次部署与慢加载修复

用户明确要求直接部署到服务器。[部署前检查](https://github.com/nanashiwang/Xboard/actions/runs/39926320878)确认旧版本 f4f3849；与 85009b4 比较无新增迁移，仅首页及已发布的桌面核心版本兼容逻辑。锁定完整 revision 的[首次部署](https://github.com/nanashiwang/Xboard/actions/runs/39926610734)于北京时间 16:44 成功，容器 Healthy、运行 revision 为 85009b4，日志确认 Nothing to migrate。两个域名首页/下载/公开配置均 200，未登录用户信息接口均 403，五个首页静态资源与提交逐字节相同。

正式浏览器验收发现真实网络慢加载竞态：返回首页后在 defer 启动器到达前点击注册，head 中保存的 home 模式与后续读取的 #/register 不一致，注册组件实际已挂载但被首页样式隐藏。修复为启动器执行时重新同步页面模式；bfcache 恢复时清除上次导航标志，脚本 URL 加应用版本避免旧缓存。

新增 5 项 Node 回归覆盖延迟启动、反向返回、捕获顺序、重复事件及 bfcache；15 项 PHP / 91 断言和 Blade 编译再次通过。真实本地浏览器主动拦住 home.js，在点击注册后释放响应，确认从 home 切为 panel 且表单可见；快速返回后再次注册通过。修正版构建、部署与最终生产复验结果见下。

### 修正版上线与最终复验

慢加载修复提交 `238cdbc` 的[首次专项 CI](https://github.com/nanashiwang/Xboard/actions/runs/39928480998)失败：本机大小写不敏感的 frontend 忽略规则漏掉 tests/Frontend 中新增回归文件。已用 `git add -f` 补齐为 `16272a231f25fdbc4e5703c7b24b81cc9ae516a6` 并推送 master；取消过时镜像任务，避免旧构建覆盖 latest。最终[首页 CI](https://github.com/nanashiwang/Xboard/actions/runs/39928577358)完成 5 项 Node、15 项 PHP / 91 断言及 Blade 编译，[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39928577305)和[双架构镜像](https://github.com/nanashiwang/Xboard/actions/runs/39928577323)均成功，两个平台 OCI revision 均与完整提交匹配。

锁定该 revision 的[正式部署](https://github.com/nanashiwang/Xboard/actions/runs/39929108999)于 **2026-10-23 17:04:47（北京时间）**完成，生产容器 Healthy，运行镜像 revision 为 `16272a231f25fdbc4e5703c7b24b81cc9ae516a6`；镜像 ID 为 `sha256:5b5f163dc09e064b60caa3c0d5558b5fbc993cd0538e595455caa3d9419f3e8a`。日志确认 Nothing to migrate，无新增数据库迁移；未调整 DNS、反代或节点配置。

- [主站](https://taige.us/)与[备用域名](https://board.taige.us/)均回读版本 `20261023-16272a2`；首页、下载页与公开配置各返回 200，未登录用户信息接口各返回 403。主站五个首页静态资源逐字节匹配最终提交，启动脚本使用新版缓存标记。
- 正式浏览器通过登录、返回首页后注册、注册刷新和未登录套餐重定向；390px 手机无横向溢出，菜单、指南锚点及 FAQ 展开正常；1536px 桌面与手机完整截图已目视检查。实际暂停生产 home.js 响应，在旧 head 模式为 home 时点击注册，再释放响应，确认最终 panel / display:block、注册表单可见，测试中无 pageerror。未提交真实注册或支付。
- 复验期间主站与备用路径曾有 30 秒连接超时，浏览器一次等待 load 超时；随后的完整 13 项 HTTP/资源复测与分步浏览器交互全部通过。此为当前环境的有限样本，不把重试成功写成全网卡顿已解决；网络配置保持不变。

本轮最终文档按中文 `[skip ci]` 独立提交并推送 master；提交前回读本段、README、能力地图和决策笔记，执行笔记/链接/差异检查，推送后按精确 SHA 从 GitHub 回读 README/progress-log。网站沿用 GHCR 镜像发布，没有独立网站 GitHub Release 或安装包，不触发桌面客户端发布；本地无关改动继续保留。

## 2026-10-23：卡皮巴拉移除重复顶部栏

用户本地试用后指出，每页顶部的 `A LITTLE CALM, EVERY DAY`、页面标题与连接状态重复占用空间，要求去掉。

- 删除四个页面共用的可见顶部栏及对应样式，主要内容直接从顶部开始；保留不占布局空间的辅助阅读器标题。
- 深浅主题切换移至侧栏底部，窄窗口仍可使用；首页连接卡片与额度异常提示继续展示实际状态。本次仅调整展示，不修改账号、套餐、节点或代理逻辑。
- 本地前端 6 项测试、类型检查与生产构建通过；macOS 应用/DMG 已构建，codesign 深度校验通过。Playwright 核对四页面顶部栏移除、内容顶部为 29px、主题开关位于侧栏；原生应用启动后窗口读取工具超时，随后用户明确反馈「已经没有顶部栏」，确认本机新版界面已生效；760 × 620 深色小窗口无横向溢出，主题开关可用。
- 版本 [0.1.0-alpha.2](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.2) 已预发布，指向 `e86d777c56ef891135c6436c5a35b7565c12d601`；[Actions 39920855284](https://github.com/nanashiwang/Xboard/actions/runs/39920855284) 四个构建目标和 publish 全部通过。5 个安装包、源码 ZIP 与校验清单均 uploaded，6 个安装/源码附件全部实际下载并通过 SHA-256，摘要与 GitHub 资产一致；源码中 App.tsx、CSS 和版本文件与提交一致。重复 push 构建主动取消，文档检查 39920698115 与 Docker 构建 39920698069 均通过。机械布局调整不新增架构决策，原有边界见[桌面客户端笔记](./.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)。没有生产部署。实现提交已推送 master，并从 GitHub 按精确 SHA 回读 README/progress-log 核对一致；本段发布记录另作纯文档提交。

## 2026-10-23：卡皮巴拉桌面客户端首版

用户反馈额度耗尽只有手动刷新订阅才出现提示，随后批准 Windows、macOS、Linux 自有客户端，名称为卡皮巴拉，并要求水豚 Logo 与首页。后续指定两张参考图：第一张背旅行包的水豚作为首页，第二张蓝色地球头像作为桌面图标。此前 Ubuntu/Clash Verge Rev 问题已由用户自行解决，本任务没有继续修改原 TUN 或订阅导入配置。

- 新增 [desktop/capybara](./desktop/capybara/README.md)，使用 Tauri 2、React 和官方固定 Mihomo v1.19.33；独立应用标识、随机本地端口和控制接口密钥。没有复制 Clash Verge 的特权服务、更新渠道或品牌资产。源图和生成提示词见 [BRAND](./desktop/capybara/BRAND.md)。
- 复用已有登录/设备/订阅接口，每 30 秒直连查询状态，连接前复查资格；失效停止连接，状态切换尝试系统通知。续期令牌进入系统凭据库，轮换串行执行，保存失败撤销新令牌。配置每小时更新，实际内核验证无效配置不会替换在用配置。
- 配置仅保留内置节点、规则、DNS 等受控字段；关闭 TUN 与外部监听，不继承脚本或本地证书路径。连接进程与界面分离，界面退出/崩溃时通过管道结束信号恢复系统代理；恢复记录供下次启动修复。已有其他系统代理时明确提示，不覆盖。
- 修复桌面接口将应用版本误作 Mihomo 版本的契约：新增 X-Core-Version 优先，旧客户端回退保留。地理数据库随包提供并校验摘要，避免首次连接临时下载。
- 本地验证：前端类型/构建与 6 项状态测试通过；Rust 5 项测试通过，包含真实打包内核控制接口鉴权及有效/无效热更新；后端 Desktop 37 项测试、287 断言通过，PHP 8.5 下有既有弃用提示。macOS 应用与 DMG 构建完成，实际原生窗口首页、打开及退出已验证。未使用真实账号、未开启本机系统代理。
- Playwright 验证未登录、登录提示、深浅主题及窄窗口；耗尽提示移至首屏、禁止连接，开发模拟数据有显式标签。新参考图已通过内置 image_gen 提取透明背景并接入首页/登录页/侧栏，Tauri 生成 ICNS/ICO/PNG；浅蓝/深蓝主题与 760 × 620 小窗口已检查，本地新素材 DMG 构建与 codesign 深度校验通过。截图为本地验收产物，不作为真实流量或线路测试证据。
- 新增 [Capybara Desktop 工作流](./.github/workflows/capybara-desktop.yml)：手动触发时构建四个目标、五个安装包，全部通过后才发布测试版。版本 [0.1.0-alpha.1](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0-alpha.1) 于 2026-10-23 12:23（Asia/Shanghai）作为预发布完成；现有 Docker push 构建和网站生产部署仍分离。
- 发布证据：初始实现 `88a7b0a`、蓝围巾形象更新 `fe5c87f` 均已推送 master；最终 [Actions 39899664777](https://github.com/nanashiwang/Xboard/actions/runs/39899664777) 的四个构建目标与 publish 全部 success。重复的同提交 push 构建主动取消，保留预发布工作流；Docker Build and Publish 39899625039 与 Agent Workflow Notes 39899623906 通过，不代表生产已升级。
- Release 指向 `fe5c87f263b39f86fadca3861441e577aadc0dd7`。Windows EXE、macOS ARM/Intel DMG、Linux DEB/AppImage 共 5 个安装包，以及源码 ZIP、4 份平台清单、1 份总清单均 uploaded。全部 6 个二进制/源码附件从 Release 实际下载后 SHA-256 通过，并与 GitHub 资产 digest 一致；源码 ZIP 完整，首页、图标源图及 ICNS 与本地提交相同。
- 两次实现推送后，README/progress-log 已按精确 SHA 从 GitHub 回读并逐字节核对。新素材原生窗口复查遇到本机锁屏而未执行；此前初版原生窗口启动已验证，本轮新素材使用浏览器验收、生产资源/打包图标比对与 macOS 构建签名检查。

边界：首版系统代理不等于 TUN；Linux 自动设置仅覆盖 GNOME/gsettings。签名自动更新、Windows 代码签名、macOS Developer ID 公证、真实账号与多系统代理权限、休眠/网络切换仍待验收。没有更改生产网站、客户端默认下载清单或现有用户安装。决策与取舍见[实施笔记](./.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)。

## 2026-10-22：Clash TUN 灰色与系统代理反馈核对

用户转述 17:35–17:36 的反馈：「TUN 模式直接是灰的」「之前没点系统代理的时候，梯子直接用不了」，后续确认客户端称为 Clash。具体是否 Clash for Windows、Clash Verge Rev 或其他分支，以及系统、版本、TUN 截图、开启系统代理后的实际访问结果均未确认。

- 当前 [Clash 模板](./resources/rules/default.clash.yaml)和 [Clash Meta 模板](./resources/rules/default.clashmeta.yaml)配置本地 mixed-port 与 rule 模式，没有 tun 字段。缺少该字段表示模板未主动配置 TUN，不等于禁用客户端的 TUN 功能。[ClashMeta 生成器](./app/Protocols/ClashMeta.php)读取模板后构造节点、代理组和规则，未发现将客户端 TUN 按钮置灰的逻辑。
- [客户端下载引导](./app/Services/ClientDownloadService.php)明确要求导入后开启系统代理。普通应用若没有系统代理、TUN 或应用自身代理设置，流量通常不会进入 Clash；导入节点本身不完成系统流量接管。开启系统代理后若同一节点能访问目标站点，只能确认该次代理路径可用，不能推导所有节点或 TUN 都正常。
- 查阅 Clash Verge Rev 官方[快速入门](https://www.clashverge.dev/guide/quickstart.html)及[服务模式说明](https://www.clashverge.dev/guide/term.html)：系统代理与 TUN 是不同的流量接管方式，服务模式让代理内核具备启动 TUN 所需权限。因此 TUN 灰色优先排查客户端本地服务、权限和内核状态；这只是排查方向，尚非该用户已证实的根因，也不能把 Verge 的菜单路径直接套用到未确认的 Clash 分支。
- [模板模型](./app/Models/SubscribeTemplate.php)实际读取数据库中的自定义内容，[已有回归](./tests/Feature/Desktop/ClashMetaTemplateTest.php)确认保留已保存模板。本轮未访问生产数据库、未获取对方实际订阅或运行配置，不能仅凭仓库默认模板彻底排除配置影响。Sing-box 默认另有 TUN 入站，本结论限于当前 Clash 反馈。
- 后续收集完整客户端名称/版本、操作系统、TUN 与服务状态截图，以及开启系统代理后同一节点的目标站点访问结果。若仍失败，再结合该次内核日志、实际规则/DNS 和节点链路定位；现阶段不修改订阅或生产服务。

本轮仅同步核对记录与能力边界，无应用行为、配置格式或架构变更，不另建决策笔记。本地 `python3 .agents/workflow.py verify` 通过（16 篇笔记），本轮 10 处本地链接及锚点检查、`git diff --check` 通过，三份记录已回读。采用中文文档提交并推送 master，使用 `[skip ci]` 避免纯记录更新触发应用镜像重建；推送后按精确提交 SHA 回读 README/progress-log。没有执行客户端实测、PHP 业务测试、应用构建、GitHub Release 或生产部署，不更新应用版本。已有香港入口未提交改动保持原归属。

## 2026-10-22：网站 Flawless 灰云入口准备

用户提供 flawless_la_01 密钥引用和 155.103.118.155 / root / 22，要求网站灰云经该跳板访问。已用现有密钥和严格 SSH 主机校验登录；未输出或提交密钥。现场确认跳板共用 newapi、MetaR、ChatShare 等多个 HTTPS vhost，故采用新增 taige.us 独立 HTTP 反代，不改现有 443 监听结构。board.taige.us 保留 CF 兼容路径，VPN 节点域名和套餐不变。

本机绑定物理网卡的跳板既有站点基线三次 HTTP 200，TLS 0.377–0.399 秒；同网直连 Xboard 源站 TLS 0.553–0.634 秒。跳板到 Xboard 源站首页严格 TLS 成功，约 0.287 秒。这是各段基线，尚非新网站入口端到端验收。新[方案](./.agents/notes/implemented/architecture/2026-10-22-website-flawless-relay.md)为 proposed；源站[只读检查](./.github/workflows/website-relay-origin.yml)复用现有 GitHub SSH Secret 与固定主机公钥，不提供任意命令执行入口。

本批准备文件在工作流验证、Python 语法与脱敏样例检查后中文提交 master；使用 [skip ci] 避免纯运维工作重建应用，随后仅手动运行源站 inspect。证书、源站变更、DNS 切换、续期和业务验收仍待完成；无应用版本或 Release 发布。保留既有香港入口脏改动。

### 切流前配置与验证

跳板独立 taige.us 证书已签发（到期 2027-01-20），新增 vhost 严格 HTTPS 回源、gzip 和 ACME 本地优先/源站回退；nginx -t 与 reload 成功，15 份既有配置 SHA 未变，原业务抽查及 relay-monitor 最近执行成功。证书仍待切流后 reconfigure 为 webroot 并模拟续期；尚未修改主域 DNS。

同物理网卡、禁用请求代理、固定目的 IP 的交错三轮：首页跳板 3/3，0.730–0.851 秒；CF 3/3，0.822–0.905 秒。公开配置跳板 3/3，0.661–0.789 秒；CF 2/3，成功 0.728–0.747 秒，一次 TLS 已完成但 15.452 秒 HTTP/2 失败、无响应。JS 跳板 3/3，1.658–1.758 秒、gzip 约 434 KB；CF 3/3，1.326–1.751 秒、HIT 约 420 KB；解压后均 1,420,663 字节，SHA 相同。短样本支持尝试改善间歇失败，不证明全部资源或所有运营商更快。下载页与前 1024 字节 Range（206）在跳板/源站完全一致；/ws 两路均 502，属于源站现状，未标为 WebSocket 业务成功。

源站只读 [Actions 39753987323](https://github.com/nanashiwang/Xboard/actions/runs/39753987323) 成功，确认原配置 SHA、证书 webroot 与续期 hook。新增 hash 守卫的 prepare/apply/verify/rollback，精确限定 taige.us vhost，临时身份测试仅允许本机/跳板并清理，不重启应用；12 项操作回归通过后才提交，实际源站应用与验证另按工作流结果记录。上一准备提交 322760e 已推送且 README/progress-log 精确 SHA 云端回读相同。本批仍为运维文件，无应用版本或 Release。

### 实际切换与验收

源站 [prepare 39756159130](https://github.com/nanashiwang/Xboard/actions/runs/39756159130)、[apply 39756287192](https://github.com/nanashiwang/Xboard/actions/runs/39756287192)、[verify 39756539312](https://github.com/nanashiwang/Xboard/actions/runs/39756539312) 均成功。原配置 SHA 为 4c2274c91eb95672dad7d5a6016313597f91bf61845ae36c8bec839d136ab615，最终为 4625d1ef7e981fa42365fdde775bcd37605c6256835a5f9e166b8d8118bd5029；备份位于源站 `/root/xboard-backups/website-relay-origin/20261022-flawless-website/`。只改 taige.us HTTPS vhost；board、HTTP ACME 与其他 include 文件保留。源站直连及经跳板携带伪造身份头后，真实 IP、HTTPS、Host 断言全部为 true，源站 ACME 经跳板回读成功，临时 location/listener/文件均清理。验证范围为真实 HTTP 代理头及运行容器内已安装的 Laravel TrustProxies；未冒充客户登录，也未重启 Caddy/Octane。

用户在保存动作前明确确认灰云切换和临时 TXT 清理后，约北京时间 17:37 将主域改为 A 155.103.118.155、仅 DNS、TTL 自动（实测 300 秒），仅删除本次 `_acme-challenge.taige.us` 验证记录。两台权威 brianna/kenneth、公共 1.1.1.1/8.8.8.8 均返回新 A，AAAA 为空；权威 TXT 已不存在，board 仍解析 CF 两个 IPv4。浏览器控制台实际显示该记录，登录页正常、捕获的 warn/error 为空。证据截图随本次交付保存，不写入仓库。

跳板证书 reconfigure 为 webroot/http-01，模拟续期成功并执行 nginx -t/reload hook；certbot.timer active/enabled。源站仍用原 webroot 续期，本轮验证 challenge 转发，没有执行源站完整 ACME 模拟。跳板 15 份原配置 SHA 保持，既有业务抽验成功，relay-monitor 最近执行 success/0。旧证书的 manual_auth_hook 字段仍保留在 Certbot 文件中，但当前 authenticator 已是 webroot，续期模拟实际使用 HTTP 验证。

切流后使用物理网卡与公网 DoH 解析（不固定 taige 目的地址），首页、公开配置、JS、下载页 4/4 HTTP 200，remote_ip 均 155.103.118.155、无 CF-Ray/缓存头、gzip 正常；完整请求 3.45–4.55 秒，包含该测试方法的 DNS 开销。追加一次首页在 15.005 秒超时：DNS 3.459 秒、TLS 完成时刻 3.858 秒、未收到首字节；不把该样本排除或直接归因 CF。随后固定新公网 IP，HTTP/1.1 与 HTTP/2 × 首页/公开配置 × 三轮，共 12/12 HTTP 200，总耗时 0.652–0.766 秒。两个协议均成功，没有依据单独关闭 HTTP/2；尚未定位追加超时根因，不承诺全天稳定或所有运营商提速。未执行真实支付或客户认证业务。

实施与回退见[网站运维](./docs/zh-CN/installation/website-relay.md)和[决定](./.agents/notes/implemented/architecture/2026-10-22-website-flawless-relay.md)。实施提交 bbc0f8e 已推送 master，README/progress-log 按精确 SHA 云端回读一致；本批收尾继续执行笔记/相对链接/diff 检查、中文提交推送和精确回读。纯运维配置使用 [skip ci]，无应用镜像更新、应用版本或 GitHub Release；原香港入口未提交工作保持原归属。DNS 缓存可能短期延续旧路线，board 为手动备用而非自动双活。

## 2026-10-22：网站 Cloudflare 路径与访问耗时核对

用户询问 Xboard 的 taige 网站是否走 CF，并反馈访问慢。本轮只读访问线上公开站点、检查浏览器登录页与仓库入口代码；未修改网络或生产配置。面板域名与节点域名的职责见[既有域名决定](./.agents/notes/implemented/architecture/2026-10-22-independent-node-domain.md)，本轮没有新增架构决定。

- 北京时间约 15:54 起，Cloudflare DNS-over-HTTPS 返回 taige.us 与 board.taige.us 的 A 记录为 104.21.13.31、172.67.132.124；两个站点均 HTTP 200，响应包含 server: cloudflare、CF-Ray 的 LAX 后缀及 Via: 1.1 Caddy。此为公开路径证据，没有读取当天 CF 控制台规则。
- 本机系统 DNS 返回 198.18.0.195/196 的代理虚拟地址，因此测速经过当前代理路径，不能用作大陆无代理或其他运营商的结论。curl 使用 Mozilla/5.0、压缩和全新连接，小样本并非持续监控。
- 三次首页 HTTP 200，总耗时 2.140/2.089/2.050 秒；公开配置 HTTP 200，为 2.152/2.080/2.066 秒；这六次 TLS 完成耗时约 1.439–1.531 秒。首页与配置均 no-cache, private / CF-Cache-Status: DYNAMIC，不能把用户私有 API 改成公共缓存。
- 主资源 /theme/Xboard/assets/umi.js 前两次 HTTP 200，2.888/2.799 秒，gzip 传输约 420 KB，CF 缓存由 MISS 转 HIT，Cache-Control: max-age=14400；第三次新连接 25.003 秒超时，没有收到 HTTP 响应。没有证据称缓存或压缩未启用。
- 独立追加一次同连接顺序请求：首页 2.060 秒、TLS 1.441 秒；复用连接后配置 0.524 秒、JS 0.913 秒，后两次新建连接数为 0。这支持当前路径建连开销明显；不能把握手后的等待直接当成后端执行时间，尚未完成源站回环及大陆对照。
- 浏览器到达 taige.us/#/login，登录表单可见，未捕获 warn/error；公开配置 is_captcha=0、is_recaptcha=0。只验收未登录公开页面，不扩展为登录后全部业务性能正常。
- 代码核对：首页同源加载 umi.js，API 同源 /api/v1；本地主包约 1.42 MB，包内存在 Iconify 外部域名，但未证实当次页面发起相关请求，不将其列作已确认瓶颈。

后续先补反馈用户的实际网络、代理开关与慢的环节，再对比用户→CF、CF→源站和应用处理；不直接以关闭 CF 为确定提速方案。本轮仅文档记录，保留既有香港入口未提交工作；不调整版本、不构建应用、不发布 GitHub Release、不部署。本地工作流验证通过（15 篇笔记及相对链接），暂存差异检查通过；本节使用中文 [skip ci] 文档提交推送 master，避免无业务变更时重建镜像。推送后按该精确提交回读 README 与本文件，交付结果随回复报告。

### 大陆无代理补充对照

用户明确回答「大陆网络，未开代理/VPN」。约 16:03 起补测：保持系统配置原样，仅为 curl 绑定物理网卡 en0、使用 --noproxy '*' 和 --resolve 固定当前 DNS 返回的地址，严格校验原域名 TLS。实际 remote_ip 与指定目标一致，CF trace 显示 loc=CN、warp=off；这是本机大陆网络样本，不代表其他地点、运营商或用户当时每一次访问。

| 路径与对象 | 结果 |
| --- | --- |
| CF IPv4 两个 A 地址，首页各两次 | 4/4 完成，0.736–0.937 秒 |
| 同组公开配置 | 3/4 完成，0.764–1.703 秒；另一次 TLS 已完成，等待响应 20.005 秒超时 |
| 同组主 JS | 3/4 完整下载，1.339–1.674 秒；另一次 HTTP 200 但仅收 61,190 字节，20.006 秒超时，不计成功 |
| CF IPv6 两个 AAAA 地址 | 两次 trace、两次首页、两次 JS 均完成；首页 0.914/1.328 秒，JS 1.729/2.083 秒；trace 为 CN / SEA / warp=off |
| 严格 TLS 公网直连源站 | 首页 0.880 秒；JS 2.567 秒，传输 1,420,663 字节且未含 Content-Encoding，即使请求允许压缩；仍包含大陆到源站公网耗时 |

IPv4 trace 的 colo 为 LAX，业务响应 CF-Ray 后缀出现 LAX/SJC/LHR；IPv6 trace 为 SEA，不能把 CF-Ray 后缀单独当作完整网络路由。当前样本支持境外 CF 路径存在间歇卡顿，正常 CF 下载受益于压缩与缓存；不把静态文件 HTTP 200 当作完整传输，也不把源站直连单次成功当作关闭 CF 的性能保证。两个 IPv4 地址仅 12 次样本，未评估全天或全运营商。

源站映射由[既有域名部署文档](./docs/zh-CN/installation/primary-domain.md)复核。现有密钥的只读 SSH 尝试未通过公钥认证，未扩大凭据搜索或修改认证，因而没有源站回环、应用处理时间或当天服务日志证据。后续应保持现网，用同网络重复对照并结合源站耗时再决定入口调整；源站 JS 压缩可作为独立优化候选。本轮未执行配置修改、客户端切换、重启或部署。

本地工作流验证通过（15 篇笔记及相对链接），暂存差异检查通过。补充文档沿用 [skip ci] 中文提交至 master；推送后按精确提交从 GitHub 回读 README 与本文件，无应用版本或 Release 更新。

## 2026-10-22：节点入口迁移至 lumavia.fyi

用户购买独立主域名以分开面板和节点的域名故障范围，并在恢复七云登录后明确继续使用七云。本轮保留 `143.203.200.5` 主入口和 `192.204.56.29` CF 备用，普通套餐的两个美国出口不替换，不从独享池调出服务器。决定见[节点入口独立主域名](./.agents/notes/implemented/architecture/2026-10-22-independent-node-domain.md)。

- 新 DNS 为 `node.lumavia.fyi` DNS-only A 指向主入口、`edge.lumavia.fyi` 代理 A 指向七云，CF 为完全（严格）。没有 CNAME 回旧主域。面板、订阅地址、支付回调及节点管理 API 继续使用原域名。两张源站证书均签发成功，到期 2027-01-19；现有 certbot timer 与部署后 nginx 检查/reload hook 已核验，新证书未单独执行模拟续期。
- 两台新建独立 Nginx vhost 并复用既有路由片段，语法通过后 reload。原域名站点、证书及 DNS 保留，CF-only 来源限制保持；未改 WireGuard、后端协议、端口、上游出站或运行节点项目。原路由片段内发给后端的旧 Host 保留，它不是旧域 DNS 依赖。
- 切换前新主域 57 条、CF 1 条共 58 条线路均首轮通过严格 TLS 的 Cloudflare trace 200 / 实际出口和 Google 204；58 条随机无效 UUID 均拒绝，随后有效身份复核通过。新主入口首次 reload 后立即读取曾命中尚未退出的旧 worker，随后独立请求正确证书并完成全线路验收，未将该瞬时结果当作持续故障。
- 数据库先做一致性备份，事务起始取得 SQLite 写锁后一次更新 **74 条**记录（69 主入口、5 CF，含固定别名与已停用项）的 host / TLS SNI / WebSocket Host，以及原入口监控 #1 的 host；停用项仍停用。全量 **135 条**节点对照备份除这三处域名与正常运行字段外一致，实际倍率、路径、ID、父子关系、权限、机器与来源保护保持。
- 切换后重新按实际数据库生成 58 条出站，双目标 HTTPS 再次全部首轮通过。四档 × Clash Meta/Shadowrocket 共 **8/8** 实际 HTTPS 订阅通过：**14/22/34/47** 条、名称唯一、全部 host/SNI/WS Host 为新域且严格 TLS。旧主域和旧 CF 各抽验一条真实代理通过。用户应更新原订阅；未更新客户端继续走旧域兼容入口。
- 11 个启用固定别名与公开源的父后端、host、port、协议、倍率相等，对应源路径已实测；本轮未额外使用客户身份或触发固定用户订阅。固定绑定在应用和清理事务内保持；期间原健康任务产生两次 exit_failed 自动迁移（一条发生在切换前、一条在切换后），不能把原有健康迁移描述成永久固定或因域名成功而全部可售。25 个既有客户身份/余额/权益、5 个套餐、49 个订单、两套探针与 20 台机器配置保持；用量、在线状态、心跳正常变化不纳入静态配置不变量。
- 两套探针均收到晚于切换的全部节点样本，覆盖自建 17 条及拓展 41 条；拓展 41 条当时均 healthy，NAS 样本仍有 degraded/超时，入口健康样本也有失败。入口切换后前五次为两次成功、两次等待首字节 8 秒超时、再次成功；最新成功样本 1792608215，总耗时 585.73 ms。失败时 DNS/TCP/TLS 已完成，未归因具体超时根因。记录原始波动，不修改阈值或强制标绿，不把服务器侧全通过宣称为大陆运营商或 NAS 长期稳定。上游保护 timer active/enabled，最近拉取成功、撤下数量 0；原入口 ID、监控身份、隧道映射和机器资源采集保留。
- 五个临时 QA 账号及其统计已删除；跨节点同步周期后，在新主入口和新 CF 各验证旧 QA 身份拒绝，同路径有效监控身份仍成功；第二次仅清理这五个 ID 的迟到统计，残留为 0。备份 integrity_check=ok，完整客户端配置和临时登录密码在交付清理，不写入仓库。

面板容器 `storage/app/backups/lumavia-20261022/` 保留一致备份与精确 before/after；宿主同名 backups 目录保留脱敏验收结果；两台入口 `/root/xboard-lumavia-20261022/` 保留站点回退材料。回退只恢复本轮域名字段与相关站点，不整库覆盖后续订单、用量或分配。新域名隔开注册域名风险，仍共享部分 DNS/管理账户和入口资源，未实现面板故障下冷启动独立运行。

本轮为生产配置与文档更新，Nginx/PHP 语法、15 篇笔记门禁、相关文档链接和 diff 检查通过后中文提交推送 master，再按精确 SHA 从 GitHub 回读 README/progress-log。没有应用源码变更、镜像构建、应用部署或 GitHub Release；运行 OCI revision 仍为 `f4f3849045b7d71f1d2dd4b6e42e73480cbc9c68`，容器启动时间保持 2026-10-19 08:11:06 UTC。原香港入口未提交工作保持原归属，不纳入本次提交；最终提交与回读结果见本轮交付。

## 2026-10-22：节点短名称与美国家宽 2 倍率

用户要求名称只保留国家、倍率及家宽/原生 IP 属性，并明确全部自建美国均标家宽。线上改为 `国家两位编号｜倍率×｜可选属性`：普通美国为 `美国01｜2×｜家宽`、`美国02｜2×｜家宽`；编号固定跨套餐一致，避免 Clash 名称和 Sing-box tag 重复。家宽属性采用用户定义；香港 U36/U37 的原生 IP 沿用上游声明，未独立核验。

- 13 个自建美国出口覆盖普通两个、独享池十一个，后端、公开源与固定别名共 39 条倍率记录同步 2×，71 个显示名称统一；隐藏计量后端保留运维名，6 条已停用的重复 CF 记录保持。固定套餐文案同步 2 倍，其他线路 1×/2×/5× 不变。供应商、入口阶段、自建/拓展、U 编号和限制尾缀不再出现在客户端；UDP/共享限速仍按原规则执行并保留运维映射。
- SQLite 先做一致备份。首次事务因 `database is locked` 在第一条更新失败并回滚；调整为有限 busy timeout、事务起始先取得写锁与重试后成功，无需停止业务。最终 135 条节点仅有批准名称/倍率字段变化，25 个既有身份权益、49 个订单及两套探针配置保持，5 个套餐只有专属倍率文案变化；备份 integrity_check=ok。
- 原生后端仅改名称/倍率不会触发 ServerObserver 配置同步或重启。四档 × Clash Meta/Shadowrocket 共 8 项真实 HTTPS 订阅均 200，数量保持 14/22/34/47、名称唯一且不含上游凭据。独享在回滚事务内只读验证为一个 2× 美国别名与 1× 香港备用，没有用订阅读取提交分配变动。
- 13 个美国家宽出口、一个日本自建 1× 对照及一个第三方 2× 对照最终全部实际 HTTP 200。首轮 4 条未完成且未入账，稍后重试全部通过。专用客户端排除 SOCKS 握手，精确统计真实代理应用字节；13 条家宽合计原始 16,474 字节，扣量 32,948 字节；日本对照 1,167 字节按 1×，第三方对照 2,408 字节按 2×。四名有测试流量账号的上传、下载、倍率统计逐项相等；第五名只验证订阅、无流量。测试未使用客户身份，五个 QA 账号验证后删除，旧测试身份实际请求已拒绝。
- 配置过程未写固定分配；既有健康调度期间记录一次 `exit_failed`，原出口 7 自动迁到 8，不能宣称绑定始终未变。原 NAS 观测仍有波动，未手动修改 healthy；拓展探针 41 条健康、来源保护 fetch_ok 且撤下 0 条。名称修改不会修复既有网络波动，也不改健康迁移规则。

[实施决定](./.agents/notes/implemented/simplification/2026-10-22-node-names-and-residential-rate.md)、[公开映射](./.docker/node-presentation.json)与[拓展运维](./docs/zh-CN/installation/upstream-extension.md)已同步。生产容器 `storage/app/backups/naming-20261022/` 保存一致性数据库、字段变更清单和应用结果，宿主同名 backups 目录保留脱敏验收结果；回退只恢复清单中的名称/倍率及套餐文案，不整库覆盖用量、订单或分配。旧 `dedicated:attach-owned` 初始导入命令仍限制 1 倍，维持对 2× 池的拒绝；`dedicated:prepare` 与仓库 plan.json 保留历史 1× SOCKS 初始化契约，未把模板文案单独改 2× 造成扣量不符。两种旧流程均不适用当前池，新增导入需另行适配。

本轮为配置与运维记录更新；相关 5 项保护/分档回归、字段映射/名称唯一性、本地链接、工作流及差异检查后中文提交推送 master，再按 SHA 回读 README/progress-log。应用运行版本仍为 `20261019-f4f3849`，没有重启节点、构建或部署新应用镜像、发布 GitHub Release；此前未提交香港入口工作不纳入。

## 2026-10-22：第三方拓展线路实际接入

用户看到只有六条自建而非规划的十四条，确认后要求实际接入。本轮将全部 41 条第三方线路发布到四档普通套餐，累计拓展 8/16/28/41，加上自建 6 条后真实订阅 **14/22/34/47**。之前的评估与规划记录仍是历史阶段，不能当作当时已上线。

- 承载机为第一阶段服务器，独立机器 21、独立非 root 服务；41 对公开/隐藏记录为后端 359–439 奇数 / 公开 360–440 偶数，回环端口 37001–37041，专用 nft 阻止公网后端访问。共用 TLS 入口，未改原自建隧道/路由。全部原 53 条节点配置、25 个既有身份与权益、5 套餐及 49 个订单对比备份保持，独享启用池仍 11。
- 3 条公共 CA 校验、38 条首次信任公钥固定；非 QUIC 自签名将连接 IP 与公钥配对，解决 DNS 轮换导致的错配。28 条 IPv4 TCP 从另一服务器比对相同；IPv6/QUIC 不声称独立认证。没有全局关闭证书校验，源凭据只留私有服务器配置。
- 承载机全 41 条双目标 HTTPS 成功；完整面板鉴权/入口转发后最终 41 条 HTTPS 成功、33 条 UDP DNS 成功。8 条美国对 1.1.1.1/8.8.8.8 的 UDP 请求均未通过，名称明确限制。四条低流量共享双向 2 Mbps，首次 policing 默认 MTU 2 KB 误丢 TLS 包，修正为 65536 后 HTTPS/UDP 通过。一次 2 MiB 下载未在 40 秒完成，限速为上限，不宣称持续速度。
- 41 后端的十类账号权限矩阵符合；42 次真实越级、到期、耗尽、封禁、未付费、独享与无效 UUID 被拒绝；原自建 6/6 通过。四档最低权限代表线路复测通过。临时账号分别测试 1x/2x/5x，快照中用户计费、后端字节乘倍率和用户统计同为 6,230,856 字节，公开记录零上报，没有重复扣费；九个测试账号随后删除，旧测试身份真实请求被拒绝。
- 四档 × 两格式实际 HTTPS 订阅共 8/8 HTTP 200，条数准确且不含上游身份；测试器最初误用 Shadowrocket URI fragment 读取名称，按实际 remark 参数后正确核对。信息提示不算代理线路；客户原订阅地址不变。
- 上游保护每 5 分钟检查额度、有效期与批准来源指纹，变化/消失/歧义仅撤下对应条目，新增未知源不加入；未实现未经核验的凭据自动替换或自动重新上架。单候选撤下、真实拒绝、恢复与再请求通过；原管理 WebSocket 8076 不可达，REST 轮询约 60 秒，第一次过早拒绝测试失败、跨周期后成功。停用后的最后一批报告可能被现有 enabled 鉴权拒绝，不能称停机计量无损。
- 探针 2 从面板服务器每 300 秒覆盖 41 条，每天每条 64 KiB 上下行完整性检查；连续两轮 41 条均按原规则判为 healthy，82 项 64 KiB 上下行完整性检查全部通过；NAS 探针 1 的 17 条及独享健康判断未改。原生服务验收约 45 MiB 内存、0 次重启；短期观察不替代长期稳定、并发容量或运营商测试。

原始一致性 SQLite 备份与映射在容器 `storage/app/backups/upstream-20261022/`（integrity_check=ok）；宿主同名 backups 目录保留受限保护配置与验收结果；第一阶段 `xboard-upstream-review/deploy-backup/` 保留局部回退材料。详情见[实施决定](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)、[运维](./docs/zh-CN/installation/upstream-extension.md)、[分配清单](./.docker/upstream/allocation.json)。回退只撤本轮拓展，不整库还原。

本轮是生产配置、运维脚本与记录更新；本地保护/分档 5 项回归、PHP/Python/shell 语法、13 篇笔记工作流和链接检查通过。按项目约定中文提交至 master 后，按提交 SHA 回读远端 README/progress-log；最终提交与回读结果见本轮交付。无应用源码或镜像更新，运行版本仍为 `20261019-f4f3849` / OCI `f4f3849045b7d71f1d2dd4b6e42e73480cbc9c68`；未触发应用构建或 GitHub Release，既有未提交香港工作未纳入。

## 2026-10-21：自建美国出口按套餐拆分

用户要求四档普通套餐只保留两个现有自建美国节点，其余用于独享。本轮已实际应用生产权限，第三方订阅仍未接入；更新后的拓展规划目标为 **14 / 22 / 34 / 47** 条（自建每档 6 + 第三方累计 8/16/28/41），取代上一轮基于全部美国共享出口的总数。

- 按 IP 核对为 13 个美国出口，16 条普通美国订阅记录中四个 CF 条目共用一个 IP。保留 #319 → #332（美国 06，38.244.38.191）和 #148 → #147（CF 基础备用，192.204.56.29），两条有新鲜成功观测、没有固定账号/预留占用，并分属第一阶段与 CF 入口。其余 11 个去重出口继续使用原固定池别名，原公开源记录只给监控组；普通账号不能通过旧地址认证这些后端。
- 两个保留出口的固定池项 #11/#18 停用，对应别名 #345/#352 隐藏；重复 CF #150/#156/#158 与后端 #149/#155/#157 清空权限并停用。全部记录保留以便局部回退，没有整库恢复或删除账号/订单。
- 复用专用监控账号 #33，迁到新内部组 6（非销售组、无套餐关联、仅一个监控身份），不改其 UUID/令牌、额度或有效期。池后端仅组 5/6，两个普通美国后端仅组 1–4/6；香港、日本、荷兰、罗马尼亚保留原客户权限并允许监控。探针移除三个重复 CF 后为 17 条，入口隧道映射不变。
- 应用前六条保留普通线路实际 HTTPS 6/6 成功；保存 SQLite 一致性备份（integrity_check=ok）和字段回退快照。首次事务把分配锁 allocation_version 变化误判为配置漂移，在实际权限修改前回滚；标准输入 PHP 的 STDERR 常量不可用也使异常输出不符合 JSON。修正为业务字段指纹和 php://stderr 后重新预览，确认候选差异一致再应用；未把错误命令退出码 0 当作成功。
- 应用事务中四档可见 ID 均为 `[148,319,325,354,356,358]`，独享启用池为 11；套餐条款与当时的固定绑定未变。前后对比 25 个既有账号的凭据、余额、套餐、额度、限速、设备限制和有效期，仅专用监控组变更；测试产生的真实用量正常累计。原固定订单金额/周期/状态保持。
- 新增监控组隔离回归，相关 **12 项测试 / 99 断言通过**；本地 PHP 8.5.9 有一项现有弃用提示。Python 与嵌入 PHP 语法检查通过。生产 **48/48 项**真实请求符合预期：13 次监控、6 次普通线路、1 次固定出口、1 次香港备用成功；26 次越权和 1 次无效 UUID 拒绝。Clash Meta / Shadowrocket 两种实际订阅输出 × 四档 = **8/8 项**通过；11 个池后端均无普通组账号，17 条探针配置无错误且已收到切换后的真实新样本，机器 2 仅运行 CF 基础后端。
- 审计发现原 `getAvailableServers()` 会按健康状态迁移固定分配，因此运维验收改为健康前置检查与回滚事务，不用读取订阅触发迁移。健康日志显示本轮应用前已有多次 exit_failed 自动迁移，应用后仍按原调度迁移；48 项验收时固定账号为一个美国分配出口与香港备用，实际连接成功。最新健康快照为 3/11，其他等待真实观测恢复；未手改健康或放宽阈值，不能将配置数量解释为同时可售容量。
- 本机默认路由经 utun，旧代理权限撤销后 SSH banner 为空；绑定 en0 的管理连接 1.82 秒取得真实 SSH banner。后续管理和验收通过独立连接执行，没有改系统代理。客户需刷新订阅并选择保留线路。

操作快照位于生产容器 `storage/app/backups/us-split-20261021/`，成功应用数据库备份为 `database-20261021-234438.sqlite`；宿主 `backups/us-split-20261021/` 保留执行与验收脚本。回退只还原本轮节点、池项、监控字段并同步运行态，先核对当前绑定，不覆盖后来订单和用量。方案与具体映射见[拆分决定](./.agents/notes/implemented/architecture/2026-10-21-owned-us-package-split.md)。

已更新固定池生产清单、运维验收脚本、回归测试、第三方规划基数和导航。13 篇笔记工作流门禁、263 个本地链接、差异与 11 出口清单/41 条第三方分档核对通过；随后中文提交推送 master，并按精确提交回读 README/progress-log。本次为生产配置与运维更新，无应用源码变更；实际运行 OCI revision 仍为 `f4f3849045b7d71f1d2dd4b6e42e73480cbc9c68`（`20261019-f4f3849`），没有构建新应用镜像、替换生产程序或创建 GitHub Release。原未提交香港入口工作保持原归属。

## 2026-10-21：四档套餐双线路分配规划

用户后续明确希望把第三方订阅全量分档加入四个普通套餐，价格越高节点越多，并保留自建与第三方两种路线。本轮完成规划；原评估的少量备用建议不再代表本次目标，但其抽测范围和风险记录继续保留。

- 只读生产套餐确认：轻量 ¥9.9/月、25 GB、10 Mbps；标准 ¥20/月、50 GB、30 Mbps；进阶 ¥29.9/月、100 GB、100 Mbps；旗舰 ¥49.9/月、200 GB、未配置套餐限速。设备限制依次 2/4/5/8；普通组 1–4，独享组 5。读取未修改数据库，临时连接密码完成后删除。
- 全部 41 条分为本档新增 8/8/12/13，累计 8/16/28/41；叠加同日已核对自建数 17/18/19/20，目标总数 25/34/47/61。普通基础地区先覆盖，标准扩充欧美，进阶增加日港新与美国 Hy2，旗舰加入 IPv6、台湾及低流量候选。更高套餐表示选择更多，不依据名称宣称速度更高。
- [架构提案与逐条清单](./.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)当时为 proposed，10 月 22 日完成接入后转为 implemented。复用公开/隐藏节点、group_ids、custom_outbounds/custom_routes 与节点倍率计量；单独拓展后端将用户 Xboard 身份转换为服务端上游身份。共同入口仍是共同故障点，独享权限与固定出口池不扩展。
- 拟保留售价、总额度和现有限制，默认自建、拓展手选，明确 1x/2x/5x 及低流量用途。全部用户共享同一上游账户额度，上游容量不能按节点数或用户数放大。38 条证书校验问题、IPv6、上游共享限制、有效期/额度、实际服务器到出站和多用户计量仍待上线前完成。
- 清单校验覆盖 41 个唯一条目，排除 5 条信息项；协议数、地区数和倍率标签数与已读取订阅摘要一致。逐档包含关系、累计计数、权限排除独享、248 个本地文档链接、12 篇笔记工作流门禁与差异检查均通过。结构检查不代替生产转发验证。

本轮为文档方案，未部署中转、修改套餐或订阅模板，未运行应用测试/构建或发布新版；生产版本仍沿用已验收的 `20261019-f4f3849`。本轮文件经中文提交推送 master，再按精确提交从 GitHub 回读 README/progress-log；不创建 GitHub Release。原未提交香港入口工作保持原归属。

## 2026-10-21：第三方订阅转发可行性评估

用户提供一份第三方订阅，询问节点数量以及转发是否合适；本轮范围是评估，没有创建节点、修改套餐、部署转发或扩大独享出口池。

- 按 Clash Meta 格式读取后共 46 个条目，排除 5 条额度、到期和使用提示，得到 41 条线路：AnyTLS 28、VLESS 3、Trojan 3、Hysteria2 7。名称标注 11 个国家和地区，去重后为 39 组 server/port，不能当作 41 个独立出口 IP；各条真实落地还需逐一验证。
- 38 条配置为 skip-cert-verify=true；8 条名称标注 IPv6，其中 5 条服务器地址为 IPv6 字面值。15 条名称标注 2 倍率，2 条标注 5 倍率。标注和配置均为订阅快照，不代替供应商实际计费、并发、IP 限制与允许共享的条款。
- 使用已存在的 Mihomo 1.19.32 对 41 条线路执行独立配置检查，解析通过。已有原生节点二进制的 Go 模块信息显示 sing-box 1.13.2 和 sing-anytls 0.0.11；[官方 AnyTLS 出站文档](https://sing-box.sagernet.org/configuration/outbound/anytls/)与[Hysteria2 出站文档](https://sing-box.sagernet.org/configuration/outbound/hysteria2/)说明相关协议字段。面板 [buildNodeConfig](./app/Services/ServerService.php)支持下发 custom_outbounds/custom_routes，但本轮未验证新的生产出站配置。
- 仅抽查 3 条原配置保持证书校验的 VLESS CDN 线路：两条日本、一条韩国。独立本地内核绑定 en0、仅监听回环、无直连回退，不修改系统代理。首轮采用 Cloudflare DoH/IPv6 解析的 6 次 HTTPS 均失败；调整测试为 AliDNS DoH/IPv4 解析后，Google 204 与 Cloudflare trace 共 6/6 成功，耗时 1.881–2.932 秒，实际出口国家为 JP/JP/KR。结果说明测试 DNS/解析条件影响连通性，不能把首轮失败直接认定为上游节点故障，也不能把整次 HTTPS 耗时当作网络 RTT。
- 未对剩余 38 条关闭证书校验后测试，未完成全部节点真实出口、UDP、IPv6、服务器到上游、吞吐、并发及长期稳定性验收；没有核实上游是否允许共享/转售。账户额度与短期到期信息已向用户说明，不落入仓库。

当前判断是先作为少量地区补充或备用候选，不能直接据节点数量承诺主线路容量。若后续接入，链路应为用户 → 自有入口及 Xboard 鉴权/计量 → 受限保存的上游出站 → 目标网站；所有下游用户仍消耗同一份上游订阅额度。此处是待实施建议，不是已部署能力，不新增已实施架构笔记。

本轮仅文档更新；门禁、链接和差异检查后中文提交推送 master，并从 GitHub 回读 README/progress-log。生产应用版本保持 `20261019-f4f3849`，无应用构建、部署或 GitHub Release。完整订阅和含凭据测试配置完成后删除，仓库不保存订阅链接、令牌、上游密码或 UUID。

## 2026-10-21：节点显隐与闲置记录核对

用户要求确认节点管理中是否有无用记录，无用则直接删除，并询问 `qy_cdn_be_e88926613859a0b9` / `__自建后端|七云美国-旗舰` 为何显示服务器在线但开关关闭。

- 2026-10-21 22:38:16 UTC+8 只读生产快照共 53 条记录：20 条普通订阅入口、13 条固定出口别名、20 条隐藏后端。每条公开记录均指向现存后端；20 条隐藏后端均为 enabled=true、绑定现存机器，且至少被一个 show=true 的公开节点引用；13 条固定别名均对应已启用的出口池记录，其 shared_server_id 与 parent_id 一致。未发现孤立或无用途的节点，未执行删除或修改生产节点。
- 用户例子为后端 #157，地址 `10.77.0.2:31006`，绑定机器 #2「七云美国｜192.204.56.29」，show=false、enabled=true，权限仅组 4。公开节点 #158「美国自建｜旗舰｜CF备用」以 parent_id=157 引用它，出现在旗舰套餐及探针 #1 范围内。删除 #157 会破坏 #158 的下发和转发，不符合“没有用才删除”的条件。
- 实际后台表头为「显隐」，关闭仅表示隐藏订阅入口；[管理控制器](./app/Http/Controllers/V2/Admin/Server/ManageController.php)分别保存 show 和 enabled。[机器下发](./app/Services/ServerService.php)筛选 machine_id + enabled=true，[订阅筛选](./app/Services/ServerService.php)使用 show=true 和用户权限/出口分配。公开子节点无需重复绑定机器运行服务。
- 后台「服务器在线」表示机器心跳，节点在线数据另由[Server 模型](./app/Models/Server.php)读取自身或父节点缓存；在线、订阅可见和服务启用是不同维度。#157 本轮读取有新鲜检查/流量上报时间，累计流量不等同于当时正在承载终端用户；备用线路即使当前无活跃连接也有用途。 NAS 最近一轮 #158 的 Cloudflare 200 / Google 204 均成功，出口为 `192.204.56.29`，采样时间戳 1792593489。
- 四档普通订阅重新生成后仍为 17/18/19/20 条，现有固定账号仍为 #340 / #325。既有 20 条探针节点和 16 条入口隧道引用均保留；服务器资产表与历史出口池记录不属于本次“节点管理”清理范围。

本次为只读用途审计与说明，没有改变架构、权限或业务代码，不新增决策笔记。验证覆盖生产引用图、机器启用范围、套餐订阅集合和真实后台列名；未将心跳等同于完整连通性，也未重复进行全线路流量验收。文档门禁、链接和差异检查后按项目规则中文提交并推送 master，再从 GitHub 回读 README/progress-log。面板版本仍为 `20261019-f4f3849`，本轮没有应用构建、部署或 GitHub Release；提交和回读结果列于交付报告。

## 2026-10-21：荷兰与罗马尼亚节点接入

用户要求将荷兰服务器加入四个套餐，随后追加 `friendhosting-罗马`。范围沿用轻量、标准、进阶、旗舰（组 1–4），排除独享（组 5）。复用日本接入的协议、权限与运维决定，原地扩充[已有笔记](./.agents/notes/implemented/architecture/2026-10-21-friendhosting-japan-node.md)，不另建同义决策。

- 两台均为 Ubuntu 24.04.5、x86_64、约 458 MB 内存，原先仅 SSH 3333 与本地 DNS。服务器直连及代理 Cloudflare trace 分别确认 `185.198.165.162 / NL`、`94.131.17.12 / RO`；后者按实际国家标为「罗马尼亚」，机器名保留 `friendhosting-罗马`。
- 荷兰机器 #19、隐藏后端 #355、公开 #356，隧道 `10.79.0.19/32`；罗马尼亚机器 #20、隐藏后端 #357、公开 #358，隧道 `10.79.0.20/32`。公开节点仍用 `hk.taige.us:443`，两层权限均仅字符串组 1–4、倍率 1，不创建独享出口池记录。
- 复用已验 SHA256 `28662b4803bf5cbf3db9079b6fe24921f43b1ebb06e64ec187de6a85e548a4f0` 的原生节点二进制，非 root systemd、Go 软内存目标 128 MiB、MemoryMax 256 MiB。两台 SSH 3333 及原登录方式保留；默认路由不变。31443 仅入口隧道/回环可达，UDP 51872 仅入口源 IP；inet 规则同时覆盖 IPv4/IPv6。
- 入口逐项保存旧 WireGuard、专属防火墙、Nginx 路由和监控配置，语法检查后原子加载规则、reload Nginx；没有重启入口业务服务。入口新增两个 peer，质量探针加入预期出口，采集器同步映射。面板使用 SQLite VACUUM INTO 一致备份，未整库覆盖。
- 两台分别在隐藏阶段通过三名有效普通账号的 ipify / gstatic / Cloudflare HTTPS 与 UDP DNS（共 18 次 HTTPS、6 次 UDP）；独享及随机无效 UUID 的 4 次请求均拒绝，下发用户查询不含独享账号。美国、香港、CF、日本线路出口抽查成功，罗马尼亚验收额外检查荷兰出口成功。
- 通过后逐台公开。Clash Meta / Shadowrocket 的五组订阅共 20 项检查确认仅组 1–4 含对应节点；四档最终 17/18/19/20 条，独享账号仍只有 #340 / #325。旧节点关键字段与套餐价格、额度、速率、上架状态逐字段对照备份一致。
- 本机使用真实订阅、独立 Mihomo、绑定 en0、固定入口 IP 并保留正确 SNI，无直连回退：荷兰 4/6 次 HTTPS 成功；罗马尼亚 5/6 次 HTTPS 成功。测试配置随临时目录删除；未以心跳或延迟替代实际流量验证。后台节点管理页回读确认新机器在线、公开开关已开启且仅显示四档普通套餐。
- NAS 真实回报：荷兰 degraded（采样 1792590186），cloudflare 200/3099.63 ms、google 0/5001.33 ms (timeout)，出口 185.198.165.162；256 KiB upload 0.588 Mbps、download 0.301 Mbps；罗马尼亚 degraded（采样 1792590196），cloudflare 0/5001.15 ms (timeout)、google 204/3074.17 ms，出口 本轮 trace 超时未返回；256 KiB upload 0.66 Mbps、download 0.393 Mbps。持续样本与请求耗时保留原值，不放宽阈值或强制标绿。20 条完整线路与 16 条入口隧道均已配置；短期结果不能证明大陆各运营商速度或长期稳定。
- 面板主机直连两台公网 IPv4 的 31443 均被阻断；隧道内真实代理正常。服务 active/enabled、受限文件权限与默认路由已检查，NRestarts=0。未执行整机重启、长时间压测或外部 IPv6 连通性验收。

配置位置、受限备份和仅撤回新增条目的步骤见[欧洲节点运维](./docs/zh-CN/installation/europe-nodes.md)。入口 SSH 直连曾出现 banner 超时，改用已授权的面板 SSH 转发完成操作，没有更改认证或防火墙放宽管理入口。

本轮仅生产节点配置及运维文档，面板应用版本仍为 `20261019-f4f3849`。工作流门禁、文档链接与差异检查通过后，以中文 `[skip ci]` 提交推送 master，并按提交从 GitHub 回读 README/progress-log；提交与回读终态列在交付报告。无新应用版本、GitHub Release 或安装包构建；现有交付为 Docker CI。此前未提交的香港入口文档与笔记保留原归属。

## 2026-10-21：FriendHosting 日本节点接入

用户提供一台日本服务器，要求加入各套餐并排除独享套餐。先核对生产套餐与节点授权：轻量、标准、进阶、旗舰分别为组 1–4，独享为组 5；已有美国共享后端包含组 5，不能直接复制其授权。复用现有第一阶段入口与独立 WireGuard peer，原因和备选见[接入决策](./.agents/notes/implemented/architecture/2026-10-21-friendhosting-japan-node.md)。

- 新机为 Ubuntu 24.04、x86_64、1 核、约 458 MB 内存，初始只有 SSH 3333 和本地 DNS，无既有代理服务。直连 Cloudflare trace 返回 `ip=185.39.31.75`、`loc=JP`。
- 生产新增机器 #18 `friendhosting-日本`、隐藏后端 #353、公开节点 #354「日本｜friendhosting｜第一阶段入口」。两条节点记录均只授权组 1–4，倍率 1；不创建 DedicatedExit、不改套餐价格、额度、带宽限制、上架状态或旧节点配置。
- 节点复用已验证原生二进制，SHA256 `28662b4803bf5cbf3db9079b6fe24921f43b1ebb06e64ec187de6a85e548a4f0`。非 root systemd 运行，Go 软内存目标 128 MiB，服务 MemoryMax 256 MiB；配置 root:xboard-node 0640。
- 入口 `hk.taige.us:443` 严格 TLS / WebSocket → `wg-vpn-stage1` → 日本 `10.79.0.18:31443`。新 peer 仅配置 /32，不改默认路由；后端仅接受入口隧道或回环，UDP 51872 仅放行入口 IP。先检查 nft / Nginx 语法，再原子加载专属防火墙表和 reload Nginx；保留 SSH 3333 原认证方式。
- 发布前使用三名现有有效普通账号检查 ipify、日本 Cloudflare trace、gstatic HTTPS，各三项均成功，三项 SOCKS5 UDP ASSOCIATE / XUDP DNS 成功；独享账号与随机无效 UUID 均不能建立代理请求。原美国主线路、香港备用、CF 基础备用各一项出口 IP 检查通过。客户端配置在测试后自动删除，未关闭证书校验或添加直连回退。
- 验收后才将公开节点设为可见。按真实 ServerService 检查四档节点数 `15/16/17/18`，独享订阅仍为原两条；旧节点关键配置及套餐参数逐字段与备份一致。
- 现有 NAS 探针范围扩为 18 条并增加预期日本出口；入口观测映射及采集器 peer 范围扩为 14 条。入口采集器已实际上报 14 peers。NAS 已收到日本首轮样本：256 KiB 上传完成（约 0.765 Mbps），两目标 HTTPS 和下载达到 5 秒超时，出口字段为空；同期部分旧节点也出现相同超时，第二轮 Cloudflare 成功并识别正确日本出口，Google 仍超时；尚不能单独定位根因，不修改探针阈值或强制标绿。
- 补充从本机读取真实 Clash Meta 订阅的日本出站，以独立 Mihomo 固定该节点、绑定 en0、无直连回退进行两轮测试：6 次 HTTPS 中 5 次成功，1 次 Cloudflare TLS 请求失败；两次出口均匹配日本 IP。请求约 1.57–6 秒，确认本地实际可用且有间歇波动，不写成全部稳定。Clash Meta / Shadowrocket 的五组订阅输出共 10 项检查通过，只有组 1–4 包含日本；正式后台回读两层记录均仅四个普通组、机器在线，并已有流量入账。
- 从面板主机直接连接日本公网 IPv4 的 31443 超时，隧道内代理成功，运行态 inet 防火墙规则匹配预期。面板无 IPv6 路由，未完成外部 IPv6 连通性验证；已检查同时覆盖 IPv4/IPv6 的拒绝规则。节点内存约 12 MB、NRestarts=0；未做整机重启验收。
- 面板通过 SQLite VACUUM INTO 留存一致备份及节点/套餐/探针快照；入口保留 Nginx、WireGuard、防火墙和监控配置备份。运维位置及局部撤回方式见[日本节点运维](./docs/zh-CN/installation/japan-node.md)。只回退新增节点及配置，不整库覆盖新订单或用量。

本轮只更新生产节点配置与运维文档，面板应用镜像未升级。项目笔记门禁、文档链接及 diff 检查通过后，以中文提交推送 master，再按提交从 GitHub 回读 README/progress-log；具体提交与回读终态在交付报告中列出。使用 `[skip ci]`，无新应用版本、GitHub Release 或安装包构建；仓库现有应用交付为 Docker CI，没有 GitHub Release/安装包发布流程。此前未提交的香港入口文档与笔记保留原归属。

## 2026-10-21：复核 10/19 Actions 失败通知

用户反馈“10/19 生产部署失败，另有订单队列检查失败通知”。按北京时间 10 月 19 日（UTC 10 月 18 日 16:00 至 19 日 16:00）检索 `nanashiwang/Xboard` Actions，找到一条 Order Queue Checks 和两条 Production Deploy 失败，回读对应日志及后续成功运行。以下时间均为北京时间。

| 失败时间 / 运行 | 实际操作与根因 | 后续证据 |
| --- | --- | --- |
| 15:58，[Order Queue Checks 39219430285](https://github.com/nanashiwang/Xboard/actions/runs/39219430285) | 提交 `e40909d` 的 CI 回归：83 项测试、9 个错误均来自 `AttachOwnedDedicatedExits.php:86`，向不存在的 `storage/app` 写快照时报 `No such file or directory` | `f4f3849` 创建权限 0700 的备份目录并补充干净环境测试；16:05 的[后续 CI](https://github.com/nanashiwang/Xboard/actions/runs/39220235107)为 `OK (84 tests, 460 assertions)` |
| 16:12，[Production Deploy 39221058963](https://github.com/nanashiwang/Xboard/actions/runs/39221058963) | 日志 `OPERATION=preview-owned-dedicated`，不是 deploy；`file_get_contents(/dev/stdin)` 因容器内路径不存在而退出，未进入应用接入 | `aab063c` 将清单输入改为 `php://stdin`；16:19 的[后续运维运行](https://github.com/nanashiwang/Xboard/actions/runs/39221925218) success，最终生产验收亦通过 |
| 16:24，[Production Deploy 39222472708](https://github.com/nanashiwang/Xboard/actions/runs/39222472708) | 日志 `OPERATION=verify-owned-dedicated`；保留订单仍为 status 1，验收断言 `Retained order is still waiting; do not claim it has opened`，当时只有 3 个出口满足健康条件 | 正常探测与 5 分钟重试后，16:28 的[最终验收 39222948840](https://github.com/nanashiwang/Xboard/actions/runs/39222948840) success：订单 status 3、ready=true，200 GB 半年权益、普通账号 13/13 实际代理、固定账号及隔离/备用检查通过 |

[实际部署 39220827392](https://github.com/nanashiwang/Xboard/actions/runs/39220827392)的 `OPERATION=deploy` 于 16:11 成功，日志同时确认容器 Healthy、运行 revision `f4f3849045b7d71f1d2dd4b6e42e73480cbc9c68`。两条失败是在该部署之后的预览/验收。订单最终日志 `updated_at=1792398391` 对应 10 月 19 日 16:26:31；没有强制改健康状态或手动标记开通的必要。既有修复与取舍见[自建固定出口池笔记](./.agents/notes/implemented/feature/2026-10-19-owned-fixed-exit-pool.md)。

[Order Queue Checks](./.github/workflows/order-queue.yml)由 push / pull_request 触发，执行 PHPUnit，并非生产订单队列定时报警；[Production Deploy](./.github/workflows/deploy-production.yml)同时承载 inspect、preview、attach、verify 和 deploy 等操作，阅读通知时应核对 `OPERATION`。旧失败记录继续保留，后续成功不会把旧运行改成绿色；本轮未重跑部署或清除失败记录。

当前只读核验：已有 XTerminal 生产连接中 `docker ps` 显示应用容器 Up 42 hours；`taige.us/api/v1/guest/comm/config` HTTP 200、站内验证码开关仍为 0。首页另一次请求 TLS 握手超时，不能据此判断源站宕机；终端后续窗口不可用，未取得新的订单状态、Horizon 失败数量或镜像 OCI revision，未声称当前队列完整健康。10 月 19 日的最终业务成功以当次日志为证，不能替代今天所有节点与用户的实时验收。

结论是三条历史失败均已有对应修复或后续成功证据；本轮未发现需要重新部署的依据。只新增 README、能力地图和本段诊断记录，保留原香港入口未提交改动；执行工作流结构、文档链接及差异检查后，以中文 `[skip ci]` 文档提交推送 master，并从 GitHub 按提交版本回读 README/progress-log。无应用源码变更，无新版本、镜像构建、GitHub Release 或生产部署；提交与回读结果随交付报告。

## 2026-10-21：按确认关闭站内 Turnstile

用户要求先关 CF 认证，并进一步明确“确认，关闭站内 Turnstile”，授权范围为取消邮箱验证码发送前的人机校验，Cloudflare 其他防护保持现状。

- 本轮 Cloudflare 控制台可访问，补足前一轮未取得的配置证据：Under Attack 和 Bot Fight 均关闭、自定义安全规则为 0/5、速率限制规则为 0/1；浏览器完整性检查开启。最近可见的三条事件为浏览器完整性检查的“阻止”，时间分别为 23:58:01、23:58:28、00:07:36（GMT+8），未据此认定为反馈用户，也未改这些边缘设置。
- 站点管理后台会话已过期，改用已有 XTerminal 生产连接，在运行容器中复用 [admin_setting](./app/Helpers/Functions.php) 与 [Setting](./app/Support/Setting.php) 保存接口，仅执行 `admin_setting(["captcha_enable" => 0])`，同时按既有机制刷新设置缓存。修改前值为 1，类型为 `turnstile`；类型与密钥不变。恢复时将同一开关设回 1 即可，本次没有安排自动恢复。
- 生产持久化回读 `v2_settings.captcha_enable` 为 `"0"`；在运行容器中用空 token 请求调用 [CaptchaService::verify](./app/Services/CaptchaService.php)，结果为 `[true, null]`。该检查未发送验证码邮件或创建账户。
- 主域 `taige.us` 和旧域 `board.taige.us` 的 `/api/v1/guest/comm/config` 均 HTTP 200，`is_captcha=0`、兼容字段 `is_recaptcha=0`，类型仍为 `turnstile`。Chrome 打开主域注册页显示完整表单；DOM 中 Cloudflare 挑战 iframe 与 `.cf-turnstile` 组件数量均为 0，截图留存在本次任务附件。邮箱验证码“发送”入口仍保留。
- 这次关闭的是站内人机验证，未关闭 Cloudflare 浏览器完整性检查、托管防护或 DNS 代理，也未重启服务或发布应用镜像。对方设备上的原循环是否消失尚待其刷新重试；如仍见整页挑战，应继续按该请求的 Ray ID 定位，不能据本次设置生效宣称所有验证问题已解决。

本轮仅提交 README、能力地图与本段运维记录，已有香港入口改动保留。工作流结构、文档链接和差异检查通过后以中文 `[skip ci]` 提交推送 master，并按提交版本从 GitHub 回读 README/progress-log；具体提交和回读终态随交付报告。未变更应用源码或版本号，没有 GitHub Release 或新的镜像部署；生产配置变更已按上述步骤完成验证。

## 2026-10-21：Cloudflare 人机验证循环排查

用户最初描述“网站闪退”，随后明确为“卡在 CF 人机认证不断刷新”，发生于刚才、使用浏览器。检查覆盖北京时间 2026-10-20 深夜至 21 日凌晨；对方未提供完整网址、Ray ID、浏览器版本或网络出口信息，因此本轮无法匹配其具体请求。

- 公共请求：`https://taige.us/`、`https://board.taige.us/` 和主域名 `/api/v1/guest/comm/config` 在带 `Mozilla/5.0` User-Agent 的请求中返回 200；Chrome 能打开主域名登录、注册页面，检查到的站点控制台日志为空，未复现反馈中的循环。这仅是当前检查环境的成功样本。
- 同一公开配置接口使用默认 `Python-urllib/3.9` 时返回 Cloudflare 403，正文 `error code: 1010`；对照 Ray ID 为 `a4d946c2aebd3ccc-LAX`，属于本次检查而非反馈用户。Cloudflare [1010 文档](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-1xxx-errors/error-1010/)说明其含义为按浏览器特征拒绝；尚未读取站点安全事件，不能据此指定某条规则或认定对方同样命中 1010。
- 生产主机通过已有 XTerminal 连接只读核验：`/root/Xboard` 的应用容器为 Up 32 hours，主页显示 `20261019-f4f3849`；本轮未独立核验镜像 OCI revision、OOM 或完整重启历史。当前 `/var/log/nginx/error.log` 为 0 字节，访问日志抽查时约 11.4 万行，按 HTTP 状态位置统计 5xx 为 3 条；未关联到反馈用户，不能将这些请求视为其失败证据。
- 生产 `storage/logs/laravel-2026-10-20.log` 中 ERROR/CRITICAL 匹配 89 条，89 条均匹配 SQLite `database is locked`。唯一包含 `cloudflare` 的日志在 14:20:31，内容是向 `v2_node_probe_sample` 写入探针结果失败；这里的 Cloudflare 是探测目标，结果中记录 HTTP 200，不是验证码报错。该日志的时间字段未另行核验应用时区；数据库锁的影响范围与成因列为独立待办，不据此解释当前验证循环。
- 公开配置确认 `is_captcha=1`、`captcha_type=turnstile`。现有 [CaptchaService](./app/Services/CaptchaService.php)调用 `siteverify`，失败时返回通用验证码错误，未专门记录失败的 `error-codes`；日志未匹配到 Turnstile/siteverify 不等于验证成功。完整站点挑战页与表单内 Turnstile 组件需依据用户截图区分。
- Cloudflare 控制台本身停在验证页，未读取到站点安全事件；未完成或绕过验证码。源站日志无法代替边缘挑战日志，缺少用户 Ray ID/截图时具体根因仍未定。

后续先取得卡住页面的截图（含地址栏及底部 Ray ID，如有）和浏览器版本，按发生时间匹配 Cloudflare 安全事件；若是表单组件，补看组件错误码与 Turnstile 分析。可让同一浏览器切换手机热点做一次对照，若使用 VPN/代理可临时关闭再试，依据[官方挑战排查说明](https://developers.cloudflare.com/cloudflare-challenges/troubleshooting/challenge-solve-issues/)缩小网络与浏览器范围。本轮未关闭任何站点防护、调整挑战规则、重启服务或修改数据库，未宣称用户已经恢复。

本轮交付仅含 README、能力地图和本段记录，保留原有香港入口文档改动。执行工作流结构检查、Markdown 链接与差异检查后，以中文 `[skip ci]` 文档提交推送 master，并按提交版本回读 GitHub 的 README/progress-log；提交与回读终态随交付报告。本轮没有应用代码变更，不构建业务镜像、不创建新版本或 GitHub Release，也不部署生产。

## 2026-10-19：流量耗尽邮件提醒

用户要求流量用完后也发送一次邮件，并在代码、CI 和镜像完成后明确同意“现在部署并验证”。复用现有 SMTP、用户提醒偏好、邮件日志和 `send_email` 队列，新增独立 `send:traffic-exhausted` 每 5 分钟扫描，保留原每日 11:30 的 80%/到期提醒。默认文案明确“套餐流量已用完”，后台模板接口支持独立读取和定制；不复用已定制的 80% 模板。

- 用量 `u+d >= transfer_enable` 且额度大于 0，站点和个人流量提醒开启、未封禁且有邮箱时纳入；提醒逻辑不修改用户用量、套餐、节点资格或提醒偏好。
- `v2_traffic_exhausted_reminders` 按 `(user_id, reset_count)` 唯一记录；发送成功后标记，缓存清空和次日扫描不会重复发信。数据库原子领取避免重复 worker 同时发送；失败后 15 分钟重试，队列三次失败后扫描仍可补偿。
- Worker 重新检查用量、开关和周期，旧周期任务在重置后作废。现有手动/周期/订单/礼品卡重置递增 `reset_count`，下一周期耗尽可再次提醒。SMTP 与数据库之间崩溃窗口仍可能造成重复，不承诺严格 exactly-once。
- 本地 PHP 8.2.33 容器禁网、SQLite 内存数据库、ArrayTransport：邮件专项 **13 项 / 69 断言**、全套 **108 项 / 652 断言**通过；验证 100% 边界、独立预警、失败重试、重复领取、缓存清空、真实重置、旧任务、偏好和模板权限/定制。`actionlint`、新增只读脚本 PHP 语法、18 项运维测试及项目笔记门禁通过。没有向真实用户发送测试邮件。
- 功能提交 `c00e75355a32a207fbbcfae24002172be08a910f` 已推送 master。[邮件 CI](https://github.com/nanashiwang/Xboard/actions/runs/39194627822)（PHP 8.2.34，13 项 / 69 断言）、[节点探针 CI](https://github.com/nanashiwang/Xboard/actions/runs/39194627823)、[笔记 CI](https://github.com/nanashiwang/Xboard/actions/runs/39194627797)和[双架构镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39194627796)全部成功。镜像 `ghcr.io/nanashiwang/xboard:c00e753`，应用显示版本 `20261019-c00e753`；注册表的 linux/amd64 与 linux/arm64 镜像 revision 均为该功能提交，索引 digest `sha256:db737d4257b23b4d8f61e1c4e53c4fb05aa5e965e02efa36e0824f66dd17f55e`。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39195201349)于北京时间 11:34 完成：新表迁移显示 DONE、容器 Healthy、运行 revision 与功能提交一致。正式后台重新加载显示新版本，邮件模板管理中出现“流量耗尽提醒”，主题和实际预览正确，查看用量链接指向本站。部署沿用原 `xboard:update`，其中 `reset:traffic --force` 只重新计算重置时间，不是清空用户用量。
- 增加 `inspect-mail` 只读运维选项，提交 `b5db215`、`cc48fc1`，均使用 `[skip ci]`，没有重复构建或替换生产镜像。输出只含数量、时间、布尔开关及运行 revision，不包含邮箱、SMTP 配置或原始错误，不调用发送。11:43 的[实际核验](https://github.com/nanashiwang/Xboard/actions/runs/39195993433)成功：运行镜像仍为 `c00e753`，总开关为 true，调度时间新鲜；耗尽账号、符合条件人数、当前周期已发送/待重试及最近 24 小时耗尽邮件成功/失败记录均为 0。配置中的静态 `app.version=1.0.0` 不作为部署版本证据，版本以运行镜像标签和正式后台为准。
- 正式用户管理再次查询原诊断账号，已用 **513.5 MB / 25 GB（约 2%）**，所以当前不触发耗尽提醒；本轮没有为测试而修改额度或个人偏好，未核对这次用量恢复的操作来源。调度和无符合条件用户的结果已验证，真实耗尽邮件的 SMTP 接收/收件箱投递尚未触发，不写作已送达。后台队列运行正常，最近失败明细是部署前已有的专属订单任务，不据此归因为新邮件任务。

取舍与限制见[耗尽提醒决策](./.agents/notes/implemented/bug-fix/2026-10-19-traffic-exhausted-reminder.md)。功能及运维变更只提交本轮文件，其他任务的订单修复与原香港入口改动保留。已按功能提交从 GitHub 回读 README/progress-log 并逐字核对；最终证据以文档提交回填，再按该提交回读。项目没有 GitHub Release/安装包发布流程，本次发布双架构镜像，无 GitHub Release。

## 2026-10-19：流量邮件提醒能力核对

用户提出应在流量耗尽前向用户发邮件，并询问线上是否已有邮件功能。复用已有能力进行只读核对，没有新建邮件服务、发送测试邮件或触发批量提醒。

- 正式后台当前显示版本 `20261019-2b8c615`；系统配置 → 邮件设置已保存 SMTP 主机、端口、发件人及 SSL/TLS，邮件提醒总开关为开启。等待页面异步载入后核验，未把加载中的默认空值/关闭状态当作实际配置；不记录 SMTP 用户名或密码。
- 当前检出与该部署提交的 MailService、SendRemindMail、SendEmailJob、Console Kernel 无差异。`send:remindMail --force` 每天 11:30（应用时区 Asia/Shanghai）运行，先检查 `remind_mail_enable`；用户还必须有 `remind_traffic=true`、未封禁且有邮箱。
- `shouldSendTrafficRemind()` 的候选条件是已用比例至少 80%，但 `remindTrafficIsWarnValue()` 实际只允许 80% ≤ 已用比例 < 100%。一天一次的扫描可能错过整个窗口；已耗尽用户会被实际发送方法跳过。这是从现有实现确认的漏提醒风险，尚无该账号跨过阈值和当日任务运行的时间证据，不能断言这就是唯一漏信原因。
- `remindTraffic()` 在入队前写入 24 小时缓存，`SendEmailJob` 经 `send_email` 队列调用 SMTP、最多三次尝试；`MailService::sendEmail()` 写入 `v2_mail_log`。入队前的缓存会在发送失败后继续抑制当天提醒；命令统计会在方法提前返回后仍增加“邮件数”，因此该统计不是实际发送或送达凭证。
- 现有流量入账作业只更新用量和超额检查集合，没有在跨过 80% 时实时触发 `remindTraffic()`。默认新用户提醒开关来源于 `default_remind_traffic`（代码默认开启），但默认值不等于这个既有账号的实际偏好。
- 本轮未取得该账号提醒字段、生产邮件日志、SMTP 接受回执或收件箱结果，也未验证本次提醒任务实际运行。OS 插件只返回对应 Xboard 主机索引，凭据状态为待安全录入；不据资产索引声称服务器检查完成。没有新增权限、修改用户设置或触发发送。

后续建议复用现有 SMTP/队列，将流量检查改为短周期或用量更新后触发，保留用户退出提醒的选择和去重，并明确处理“直接跨过 80% 到耗尽”及发送失败的重试。不能简单提高当前合并任务的频率，因为到期提醒没有同等去重，可能重复发送。实施前应覆盖阈值边界、并发去重、失败重试、到期提醒和发送日志；恢复额度和邮件机制修复是独立事项。本次只交付能力与缺口核对，没有实施这些改动。

文档变更经过项目笔记门禁、相对链接及 diff 检查，按项目约定提交推送 master，随后按提交从 GitHub 回读 README/progress-log。文档提交使用 `[skip ci]`；没有应用构建、新版本、GitHub Release 或生产部署，提交与回读终态在本轮交付报告中列明。

## 2026-10-19：本机订阅流量耗尽诊断

用户反馈本机已有自有 VPN 订阅，延迟检测正常，但国外网站打不开或一直加载。核对本机 Shadowrocket、实际套接字、即时订阅、正式后台账户和现有用户下发代码；本轮不更改套餐、额度、用户身份、客户端规则或服务器网络。

- 本机运行 Shadowrocket，规则模式、系统 HTTP/HTTPS 代理 `127.0.0.1:1082` 和 TUN 均启用。检查时首页选择的是第三方「美国洛杉矶-2」，同时仍有到自有入口的既存连接；因此没有把当前代理的成功当作自有节点恢复。
- 自有订阅即时显示上传 12.81 GB、下载 12.29 GB、总额度 25 GB、剩余流量 0；正式后台筛选对应账号显示已用 25.1 GB / 25 GB、100.4%，套餐有效至 2027-09-17。页面“正常”状态不表示仍有流量；订阅提示距离下次重置 29 天。记录值按产品原单位和舍入保留，不将其当作精确字节审计。
- 使用已有 Mihomo 内核，在回环 18980–18983 开独立 HTTP 监听，每个监听固定同账号的美国 01、02、香港、CN2；入口固定 `143.203.200.5`，保留正确 SNI、WebSocket 参数、Chrome 指纹与证书校验，绑定 en0，不改变系统代理或 TUN，没有直连回退。
- 2026-10-19 10:43（Asia/Shanghai），Google、gstatic、GitHub、Cloudflare 四个目标各三轮：四条自有线路各 0/12，共 0/48；40 次 TLS 连接断开、8 次 5 秒建连阶段超时。当前 Shadowrocket 第三方节点同组对照 12/12 成功；另一次国内百度与站点请求也成功。每请求总上限 12 秒，未进行大流量测速。
- 新入口 Nginx、WireGuard 均 active，严格 TLS 的 `/healthz` 返回固定健康正文；入口到美国 02 的隧道八包零丢包，平均约 1.69 ms。另一次独立 SSH 补充检查连接失败，没有将未完成的检查列为通过。
- 同账号从入口服务器回环 TLS/WebSocket 经过原美国 02 后端访问 gstatic、Cloudflare，分别约 0.098/0.049 秒 EOF，说明这轮拒绝在绕过本机、DNS 和公网第一段后仍能复现。现有 [ServerService::getAvailableUsers](./app/Services/ServerService.php) 的 `u + d < transfer_enable` 条件会排除该已耗尽账户；[订阅信息](./app/Http/Controllers/V1/Client/ClientController.php)仍能显示节点和剩余提示，所以入口延迟数字与业务失败可以并存。未取得后端逐请求鉴权日志，不把 EOF 本身当作精确拒绝码。

本次结论为账户额度耗尽造成当前不可用；没有证据要求变更 DNS、关闭 TLS 校验或重启服务器。固定入口、小样本 HTTPS、账户资格的分层口径补充到既有[探针决策](./.agents/notes/implemented/feature/2026-10-18-node-quality-probes.md)，不新建重复架构方案。流量为何消耗至 25.1 GB、是否存在计费异常未独立对账；先前链路波动也仍需在有效账号下复测。

恢复须按用户决定补充或重置额度、确认节点重新获得有效用户，再刷新订阅并验证真实网站。本轮未改变额度或生产配置，未声称恢复。诊断结束已停止独立内核并删除含凭据的临时配置，保留原 Shadowrocket 选择与网络状态。

交付仅包含本轮 README、能力地图、既有笔记和本段证据；原有未提交香港入口改动继续保留。执行笔记门禁、Markdown 链接和差异检查后使用中文文档提交推送 master，并按该提交从 GitHub 回读 README/progress-log；具体提交与回读终态随交付报告。使用 `[skip ci]` 不构建同一业务镜像；本轮无应用版本、GitHub Release 或生产部署。

## 2026-10-19：第一段入口分层监控

用户要求区分共享第一段导致的慢速与个别出口问题。核对现有 ServerMachine、NAS 探针、实际 Nginx/WireGuard 拓扑后，复用机器资源接口，新增独立入口健康采样与显式节点到隧道映射；保留完整页面展示，不恢复仪表盘卡片或大弹窗。取舍见[入口观测决策](./.agents/notes/implemented/feature/2026-10-19-ingress-observability.md)。

- 入口 HTTPS 验证固定健康响应、TLS 和 HTTP，提供 DNS/TCP/TLS/首字节/总耗时；每共享入口每轮一次，单独统计 24 小时成功率与明细，不影响节点原统计。
- 只读入口采集器复用独立 machine 身份，上报 CPU、内存、物理网卡 bytes/s、Nginx/WireGuard 及每 peer 三包 ICMP / 握手。资源超过 180 秒失效；缺工具与 100% 丢包区分，不把 HTTP 健康或低负载当作带宽上限。
- 本地 PHP 18 项测试 / 106 断言、真实 sing-box 容器 Python 12 项测试通过；页面验证卡片、逐节点对应、内联历史、资源过期及主题/窄屏布局。标准 Docker 本地构建受 Docker Hub metadata 连接超时影响；基于已有相同依赖的 NAS 1.0.2 镜像仅替换脚本构建 1.1.0，通过真实内核回归，完整 Dockerfile 构建及实际 Compose 启动已由 CI 通过。
- 第一段只读实测：Nginx 和 WireGuard 运行，13 条隧道各 3 包无丢包；12 个美国 peer RTT 约 1.1–2.8 ms，香港约 153 ms。仅当前样本，不能代替持续稳定性与容量验证。
- 实施提交 `3f12a1ad071c3f1fa40840f9a440a32b6dce7833` 已推送 `master`；[双架构 Docker 发布](https://github.com/nanashiwang/Xboard/actions/runs/39153500598)、[探针回归](https://github.com/nanashiwang/Xboard/actions/runs/39153500610)、[笔记门禁](https://github.com/nanashiwang/Xboard/actions/runs/39153500591) 均 success。GHCR `3f12a1a` 含 amd64 / arm64，manifest digest 为 `sha256:0644c4dcceede2709df2866d79e05bb217e2ea12d8aa480a7a84bbac5fb0d2e8`。沿用 Docker 发布，无 GitHub Release/安装包流程。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39154293635) success；Docker OCI revision 已与上述提交精确对齐，后台显示 `20261019-3f12a1a`。操作前在面板 `backups/ingress-monitor-20261019/` 留存受限 SQLite 备份并通过 integrity_check。入口配置创建独立 machine #17，不重绑原节点机器；13 条映射逐条对照真实 Nginx 代理路径与后端地址。
- NAS 已升级 `xboard-node-probe:1.1.0` 并保留 agent/state 与原测速预算；安装脚本 SHA 与本地一致。NAS Compose 2.26.1 不支持 `run --pull never`，首次运行检查退出后改用已载入镜像执行 `docker run` 内核检查，再 `compose up -d --no-build` 成功。旧版本 Compose 的这次失败不影响最终持续上报。
- 入口只读服务 `xboard-ingress-monitor` 已 active/enabled；配置 root:600，服务限制 96 MiB / 10% CPU，五次连续日志 `reported: true`，每轮 13 peer。入口脚本 SHA 与本地一致；未变更业务路由、防火墙、Nginx 或 WireGuard 配置。
- 02:50 现场回读：NAS 1.1.0、17 条检测范围、入口累计 8 次 / 成功 6 次，近 10 分钟机器资源 10 条且新鲜。02:41:48 的入口 HTTPS 记录 8.003 秒超时，而同期 CPU 10.14%、内存 30.8%；成功样本约 585–610 ms。后续异常会继续保留；这些小样本不能证明带宽容量或单独确定慢速根因。
- 正式完整后台已打开入口卡片、13 条隧道映射、4 条未绑定备用及页面内入口历史，历史同时展示真实超时与资源记录；本地补充验证 390px、暗色、数据过期和接口失败保留旧数据并标失效。用户随后确认正式页存在空白；独立文档和接口可用，嵌入文档停在 about:blank。只改 src 赋值与挂载顺序的对照未解决，已撤回。改为父页显式读取同源 HTML、srcdoc 就绪确认及 15 秒失败重试，并从受控 base URL 取 origin 保持主题、配置地址和鉴权兼容；正式候选页面两次刷新、切页及本地停服后重试恢复已通过。最终加载修复提交 `2b8c615c49b81b7d244ae4cf722c3f8650a7176a` 已推送 master。
- 加载修复的[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39157522746)、[探针测试](https://github.com/nanashiwang/Xboard/actions/runs/39157522778)、[笔记门禁](https://github.com/nanashiwang/Xboard/actions/runs/39157522782) 均 success；GHCR `2b8c615` 已回读 amd64 / arm64，manifest digest `sha256:a4849f4aa7d45631fda025b98604ec0730b4939bf031266d9582c93432653097`。[最终生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39157985712) success，容器实际 revision 为 `2b8c615c49b81b7d244ae4cf722c3f8650a7176a` 且 running；浏览器显示 `20261019-2b8c615`，刷新后完整页面与真实监控恢复。
- 部署后回读 NAS 1.1.0、17 条完整线路、13 条映射隧道；入口累计 17 次 / 成功 11 次，近 10 分钟资源 9 条且新鲜。正式入口历史可打开并返回，用户原标签页已恢复完整监控概览。短期入口样本确有间歇超时，未把当前低 CPU/内存或 ICMP 无丢包写成整条线路稳定。
- 隔离验收容器与临时诊断页面已删除；本机临时 NAS/面板登录凭据、入口配置导出以及传输镜像包已删除。服务器实际采集配置按 root:600 保留，生产备份保留；未清理用户原有 PEM。
- 实施及加载修复提交的 README 与 progress-log 已从 GitHub 按精确 revision 回读一致；最终运维记录以 [skip ci] 单独提交并再次回读，不混入既有香港迁移文档改动。

## 2026-10-17：替换 VPN 第一阶段并加固 SSH

用户指定 `143.203.200.5`、root / 22、既有 `flawless_la_02` 密钥替代第一阶段；另明确允许在原香港入口和面板临时添加运维公钥，并要求结束后删除。执行前核对了既有节点、套餐、父子后端和隧道，保持现有 UUID、公开 ID、权限组与订阅地址。方案取舍见[架构笔记](./.agents/notes/implemented/architecture/2026-10-17-stage1-replacement.md)，日常维护和回退见[第一阶段运维](./docs/zh-CN/installation/vpn-stage1.md)。

### 已实施与生产证据

- 新机独立密钥登录成功；有效 SSH 配置仅接受 publickey，密码与键盘交互认证关闭，MaxAuthTries=3、LoginGraceTime=30、MaxStartups=10:30:40、X11 关闭。新连接强制密码方式得到 `Permission denied (publickey)`。
- 持久化防火墙默认拒绝输入和转发，放行管理、TLS、ACME、必要 ICMP 和已建立连接；UDP 51872 仅允许 13 个出口。Fail2ban sshd jail 使用 systemd 日志与 nftables；TEST-NET 地址实际封禁、集合存在、解封均通过。SSH、Nginx、防火墙、Fail2ban、WireGuard 服务状态及开机启用通过，限时安全回退已取消。
- 13 个出口通过新的 `wg-vpn-stage1` / `10.79.0.x` 加密路径接入，精确 `/32` 路由不替换默认路由；旧 `wg-xboard` 保留。所有出口节点、防火墙、新隧道正常，原 11 台美国机上的 CPA 与独立 sing-box 服务保持 active。
- 新 IP 切换前和原域名切换后，各完整通过 13 条严格 TLS 的 HTTPS 请求（出口 IP 逐一匹配）、13 条 SOCKS5 UDP ASSOCIATE / XUDP DNS；第二个付费用户首末两条通过，随机无效 UUID 被拒绝。
- 独立面板主机确认 13 台后端的公网 TCP 31443/24443 均不可连接；CF 基础备用线完整 HTTPS 请求返回原自有出口。第三方 outbound 数量为零，Windows 与独享家宽套餐仍维持停用。
- Cloudflare 的 `hk.taige.us` A 记录已从原香港 IP 改为新 IP，保持 DNS only。1.1.1.1 和 8.8.8.8 的 A 查询、面板系统解析及 HTTPS 健康检查均命中新入口；8.8.8.8 TCP 查询确认没有 AAAA 记录。13 条公开名称改为「第一阶段入口」，其他关键字段前后相同。
- 权限组 1–4 可用数为 14/15/16/17；两名现有付费用户各 14 条，14 台启用机器心跳新鲜。
- 安装检查曾发现 nftables 文件缺少换行、Ubuntu 默认 Nginx 的 server_tokens 与新增配置重复，均在 DNS 切换前修正。首次香港代理请求遭遇出口 DNS 瞬时超时，日志定位后重测通过，随后两轮完整验收通过；未据单次失败改变所有节点的 DNS 配置。

- 新入口的 Certbot 模拟续期通过（独立 systemd 任务 Result=success / ExecMainStatus=0），证书有效至 2027-01-09，自动续期定时器 active/enabled；原香港机仅有此证书，旧续期定时器停用，原 Nginx/节点/双隧道继续 active。首次 SSH 承载的 dry-run 因随机等待超过连接超时后出现 Broken pipe，改为服务器独立任务并禁用测试随机等待后通过。

- 原香港入口与面板的临时公钥均已删除，新独立连接确认该钥匙被拒绝；香港临时 SSH 配置已移除，恢复原有认证方式。本机本次临时私钥与三份临时密码文件已删除，用户原有密钥保留。

### 维护和交付边界

原香港机器继续作为香港出口及迁移回退点，旧入口与旧隧道未清退。此前 sing-box 订阅模板的 legacy 格式兼容问题仍为独立待办，本次未改模板，也未声称全部客户端可用；未进行大陆运营商测速、长期观察、整机重启演练或计费对账。

本次仅提交第一阶段迁移的新增运维记录，保留开始时已有的香港入口文档改动及笔记，不混入本次提交。应用源码与版本号未改；仓库没有 GitHub Release/安装包发布流程，本次不创建版本或 Release。文档提交使用 `[skip ci]`，不触发相同业务代码的镜像构建；本地结构/链接检查、提交、推送和 GitHub 回读终态在任务交付时报告。

## 2026-10-17：接入 project-decision-kit v1.0.1

### 项目反馈

用户提供 `nanashiwang/new-api` 的项目能力核对与决策记录工具包，要求修改前复用已有能力，保存方案取舍和验证结果，并要求将反馈、排查、后续行动及验证写入 README.md 和本文件，完成后回读。

### 排查结论

- 业务代码核对基线为 `61919aa`，工作分支是 `master`，远程为 `nanashiwang/Xboard`。已有 Laravel 业务接口、客户端认证/下载、专属出口、支付插件及运维说明，新增需求应先沿[能力地图](./docs/FEATURE_MAP.md)检索。
- 原先无 `docs/FEATURE_MAP.md`、统一笔记校验或本进展文件；已有一篇本地未提交网络方案提案，属于其他任务，原文保留且不纳入本次提交。
- `composer.json` 声明 Laravel ^12.0，README 两处 Laravel 11 旧说明已改为 12。管理前端子模块未在当前检出中展开，本次未进行界面或线上业务验收。
- GitHub API 核实工具包最新版本为 `project-decision-kit-v1.0.1`；Release 提供 ZIP 和 SHA256SUMS.txt，实际下载校验一致。来源及摘要见[安装说明](./docs/AGENT_NOTES.md)。
- Xboard 现有 `Docker Build and Publish` 会在 master 推送时构建 amd64/arm64 镜像；`Production Deploy` 仅手动触发。查询 Xboard Releases 列表为空，仓库没有 GitHub Release/安装包发布工作流。

### 方案取舍与已完成改动

采用工具包原装安装器和独立笔记 CI，保留原有 master 提交、镜像构建、部署规则和未提交提案。README 维护当前摘要，本文件保存逐次证据，能力地图提供检索入口，原有笔记树保存设计约束。

相比仅手工写 README，自动校验可发现结构与链接问题；相比将校验放进 Docker CI，独立流程无需镜像发布权限或业务运行时。代价是新增 Python/Bun 校验环境与文档维护工作。完整备选和边界见[本次接入决策](./.agents/notes/implemented/process/2026-10-17-project-decision-kit.md)。

### 验证结果

- Release ZIP 的 SHA256 与发布校验文件一致。
- 安装前预览无冲突；安装后 `python3 .agents/workflow.py doctor` 和 `python3 .agents/workflow.py verify` 通过：本地共 2 篇笔记，目录、格式、相对链接和归档校验通过。其中本次接入笔记已转为 implemented；另一篇原有提案保持原文与未提交状态。
- 临时目录中的 6 项校验行为检查通过：合法笔记和合法归档被接受；缺少备选方案、失效相对链接、归档内容篡改、托管文件修改均被拒绝。临时样例不写入项目。
- 再次运行安装器 `install --apply --ci` 没有写入，相关文件哈希全部不变；原有提案 SHA256 也与接入前一致。
- 本次文档中的 105 个本地链接目标存在；`git diff --check` 通过。README 与本文件已在本地回读，核对工具版本、能力边界、待办和验证记录一致。
- 暂存快照单独校验通过：只包含本次 1 篇接入笔记，105 个文档链接有效；原有未提交提案未混入。该临时快照不含 Git 元数据，归档历史对比由实际仓库与下述 CI 使用 Git 基线验证。
- 本次没有业务代码变更，不运行 PHP 业务测试或生产请求；管理界面、真实支付和节点连通性没有在本次验收。
- 实施提交 [`015240b`](https://github.com/nanashiwang/Xboard/commit/015240b7849cc19e21d24c6abbcf5d064da79ef8) 已推送至 `origin/master`。
- [Agent Workflow Notes #38975255703](https://github.com/nanashiwang/Xboard/actions/runs/38975255703) 成功：验证 1 篇已提交笔记，使用前一提交 `61919aa` 作为归档比较基线。运行日志提示来源包的 checkout/setup-python Action 使用已弃用的 Node.js 20 声明，runner 强制以 Node.js 24 执行并成功；本次保留来源包版本，后续升级时复核兼容性。
- GitHub Contents API 按实施提交完整回读 `README.md` 和 `progress-log.md`，逐字节与本地文件比对一致；远程 master 当时指向同一提交。结果补记后继续执行最终回读。
- [Docker Build and Publish #38975255672](https://github.com/nanashiwang/Xboard/actions/runs/38975255672) 已成功。GHCR 实际读取确认 `ghcr.io/nanashiwang/xboard:015240b` 包含 linux/amd64 与 linux/arm64，两者 OCI revision 均为 `015240b7849cc19e21d24c6abbcf5d064da79ef8`；清单摘要 `sha256:1e7ae3bc16db8001917f2e32bf06f9a6c254697f350bf25bdca58eb6a0144e57` 与 CI 一致。第一次读取遇到 TLS 握手超时，重试成功。
- 流水线版本步骤输出 `20261016-015240b`，日期来自 runner 的 UTC 时间；本记录日期为北京时间 2026-10-17。该输出不替代镜像内应用版本或生产运行版本验收，镜像交付以已核对的 revision 与摘要识别。

### 后续行动与交付状态

- 本地检查、实施提交、推送、笔记 CI、镜像发布及首次 GitHub 回读已完成。结果补记仅修改 README 与本文件，使用中文文档提交并带 `[skip ci]`，避免重复构建同一业务代码；最终推送后再次按远程 master 回读比对，终态在本次交付回复中报告。
- 后续业务改动按能力地图定位，更新对应记录并执行相关测试；结构检查不能代替支付结算、节点连通、权限或浏览器验收。
- 如需强制合并门禁，应另行配置分支保护；如需 GitHub Release，应先补齐版本来源、标签规范、中文说明和附件发布流程。
- 工具包版本：**v1.0.1**；Xboard 源码版本：本次不手动调整，镜像沿用既有流水线自动生成版本；GitHub Release：本次不创建；生产部署：本次未执行。

## 2026-10-17：自有香港域名入口与 WireGuard 出口

### 用户反馈与方案

用户要求仅使用自有服务器，排除次日到期机器，Windows 保持原用途；随后要求将 IP 直连节点改成自有香港域名入口，并保持已购套餐可用。入口与出口职责分开：服务器管理登记机器身份和同步状态，节点管理维护协议、订阅展示、权限组及后端关联。

复用香港 Nginx 的有效证书、现有用户 UUID、机器同步及父子节点机制；12 条美国线路经独立 WireGuard 隧道，香港本地线路走回环接口。拒绝仅替换 DNS 地址、明文公网转发和共享某个付费用户出口凭据的方案。具体取舍见[架构笔记](./.agents/notes/implemented/architecture/2026-10-17-owned-hk-wireguard-ingress.md)，部署与局部回退见[香港入口运维](./docs/zh-CN/installation/hong-kong-ingress.md)。

### 已实施配置

- 13 条原公开直连记录保留 ID，改为 `hk.taige.us:443` 的 VLESS / WebSocket / TLS，并关联 13 条隐藏后端。公开记录不再绑定运行机器，旧直连端口停止监听；4 条既有 CF 线路保留为备用。
- 12 条美国隧道采用精确 `/32` AllowedIPs，不替换默认路由；独立 `inet` 防火墙只允许隧道或回环访问后端，并覆盖 IPv6。节点启动依赖防火墙加载成功，不清空其他规则。
- TLS 证书严格校验，客户端使用正确的 SNI/Host 和支持时的 Chrome uTLS。协议及域名不代表无法识别或防封保证；美国出口仍对目标网站可见，主线路共享香港带宽。
- 第三方出口自动导入维持禁用，节点自定义第三方 outbound 数量为零；Windows 未接入节点，独享家宽套餐维持停止展示与销售。
- 首次事务切换遇到 `(type, code)` 唯一约束并完整回滚；按项目复制语义将公开节点兼容编号置空后，切换成功。没有整库回滚或覆盖用户、订单和用量。

### 生产验证证据

- 12 条 WireGuard 隧道握手与连通通过。13 条新入口逐一完成严格 TLS 下的 HTTPS 代理请求，实际出口与各自服务器一致。
- 13 条线路均通过 SOCKS5 UDP ASSOCIATE → XUDP → 普通 DNS 查询；第二个现有付费用户额外通过首末两条线路，随机无效 UUID 被拒绝。OpenDNS 出口查询超时，因此本次不声称 UDP 出口 IP 已单独测定。
- 两名现有付费用户各可见 14 条实际节点；权限组 1–4 分别为 14/15/16/17 条。14 台启用的 Linux 机器心跳新鲜，Windows 保持停用。
- 13 台机器分别通过 `systemctl is-active --quiet` 核对节点、Nginx、防火墙和 WireGuard；原 11 台美国机器的 CPA 和独立 sing-box 也正常。新后端 31443 监听，旧直连 24443 已停止监听。
- 从独立面板 Linux 主机检查全部 13 台机器的 31443/24443 公网 TCP 均不可访问；真实香港代理请求可通过私网后端。没有将启用 TUN 的本地 Mac 连接结果作为公网隔离证据。
- CF 基础备用线经完整 HTTPS 代理请求返回原自有七云美国出口，仍独立可用。
- 实际订阅的首轮 sing-box 1.13.19 内核检查发现原 DNS 模板仍使用 legacy 格式，需迁移模板后重验；这一问题与已经通过的 VLESS 后端测试分开记录。

### 交付边界与后续

用户需要更新原订阅并重新选择「香港入口」或「CF备用」线路。未做大陆运营商速度测试、全机重启演练、逐字节计费对账或所有客户端版本兼容验证。香港仍是主入口的单点与共享带宽瓶颈；原有备份和逐节点回退方案保留，不能用旧整库备份覆盖新订单与用量。

本次仓库只同步运维文档和架构记录，不更新应用二进制或版本号，不新建 GitHub Release；检查、提交、推送及最终订阅结果在完成后补记。

## 2026-10-17（晚间）：当前节点上传异常只读排查

### 用户反馈与结论

用户使用本项目节点时发现上传速度似乎为零，要求定位当前网络瓶颈。现场选中 Shadowrocket「美国自建｜01｜香港入口」，VLESS / WebSocket / TLS，系统代理为 127.0.0.1:1082，TUN 为 utun8。主要异常是仍被客户端使用的旧入口链路存在明显丢包、握手延迟及超时；DNS 切换期间缓存和既有长连接使新旧路径并存。

### 现场证据

- 本机 Wi-Fi 网关 20 包全部收到，平均 3.799 ms、最大 15.586 ms；绑定物理网卡并固定真实解析的国内 HTTPS 返回 200，用时 0.045 s。该短测未发现本地链路是主要瓶颈，不代表完整宽带上行容量已验收。
- 初始 Shadowrocket 活跃连接仍指向旧入口 103.24.217.171。当前代理的 1 MiB 下载与 256 KiB 上传在 CONNECT / TLS 阶段超时，上传字节数为零，说明测试没有进入有效上传阶段。
- 旧入口的 Nginx、xboard-node、WireGuard 均 active，负载约 0.27，约 1.4 GiB 内存可用；网卡错误、丢弃计数和当前队列积压均为零，未看到 CPU、内存或本机队列耗尽证据。
- 旧香港入口经 wg-xboard 到美国 01（10.78.0.4）：30 包发送、24 包收到，丢包 20%，平均 223.122 ms。新入口 143.203.200.5 经 wg-vpn-stage1 到同一出口（10.79.0.4）：30 包全部收到，平均 1.664 ms。ICMP 小样本不能单独证明应用吞吐，故另做下述相同身份的完整代理对比。
- 从本机绑定 en0，复用当前节点身份、路径、严格 TLS 校验，通过临时诊断进程分别固定新旧入口；目标均为 Cloudflare 测速端点。256 KiB 随机数据上传：旧入口 0.294 Mbps、传输及应答 7.125 s；新入口 1.695 Mbps、1.237 s，均收到 HTTP 200。256 KiB 下载：旧入口 0.149 Mbps、14.194 s；新入口 0.973 Mbps、2.165 s。该指标包含小请求及返回开销，握手另计，不是满带宽测量，也不能保证长期速度；诊断进程的 TLS 指纹与 Shadowrocket 不同。
- 服务器本地 1 MiB 上传至同一测速端点：旧入口 HTTP 200、约 3.63 Mbps，新入口 HTTP 200、约 55.49 Mbps。它们是服务器到测速站的短测，不能替代用户全链路速度。
- DNS 检查存在分歧：服务器侧 Google / Cloudflare DNS、客户端直连 Google DNS 及本地路由器已返回新地址 143.203.200.5，客户端绑定 en0 查询 223.5.5.5 仍得到旧地址。初期客户端查询结果及连接为旧入口；后期观察到 Shadowrocket 91 条旧入口连接与 17 条新入口连接并存。不能把所有旧连接都归因于某一个 DNS 缓存层。
- 最后通过真实 Shadowrocket 代理连续两次上传 256 KiB：第一次 CONNECT 12 秒超时、上传 0 字节；第二次 HTTP 200、262144 字节，整体耗时 2.935 s，curl 报告约 0.715 Mbps。上传并非始终为零，但恢复仍不稳定。

### 处理范围与后续行动

本次仅诊断及保存项目记录，没有修改 DNS、节点、隧道、防火墙、代理选择或重启生产服务；随机测速数据不含用户文件。已存在的入口迁移文件与其他未提交改动保持原样，不纳入本次记录提交。

下一步先让客户端重新解析入口并重建连接，再确认新请求实际连接 143.203.200.5，复测多次真实上传和下载。若新入口仍不稳定，继续区分用户到新入口的运营商路径与入口到出口的隧道；不能只因健康检查 200 或一次测速成功即报告修复。旧入口退役或切换属于独立运维操作。

### 检查与交付边界

本次只改 README 与本文件，不改业务代码或架构决策。文档回读、相对链接和 `git diff --check` 通过；`python3 .agents/workflow.py verify` 在当前工作区通过，提交快照另行核对。使用中文文档提交并带 `[skip ci]`，不重复构建业务镜像；提交、推送与 GitHub 两文件逐字节回读结果由本次交付回复报告。未运行 PHP 业务测试、未构建或发布新镜像、未部署、未创建新版本。仓库没有 GitHub Release / 安装包发布流程，本次诊断文档不创建 Release。

## 2026-10-17（晚间）：新入口上传下载复测与账号限速核对

### 用户反馈与当前路径

用户要求在重新连接后复测实际上传、下载，并定位速度受限环节。检查窗口为北京时间约 22:09–22:21。Shadowrocket 当前选择「美国自建｜02｜第一阶段入口」，实际出口请求返回 192.220.36.213；初次观察旧入口连接 0、新入口连接 88，末次旧入口仍为 0、新入口 68。因此本轮不能继续用前次旧香港入口丢包解释全部当前问题。

### 实测速率

所有本机吞吐测试均经过正在使用的 Shadowrocket HTTP 代理 127.0.0.1:1082，使用随机上传载荷和 Cloudflare 测速端点；有效样本均收到 HTTP 200 并核对完整字节数。Mbps 按十进制 bit/s 计算，MB/s 为十进制 byte/s；小样本、瞬时波动及连接建立时间会影响结果。

| 测试 | 上传 | 下载 | 口径 |
| --- | --- | --- | --- |
| 本机单连接 | 1.33 / 5.49 Mbps | 4.80 / 5.27 / 5.56 Mbps | 上传每轮 3 MiB、下载每轮 8 MiB，包含握手及请求开销；分别约 0.17–0.69 / 0.60–0.70 MB/s |
| 本机四连接合计 | 3.27 Mbps | 7.43 Mbps | 每连接 2 MiB，按合计字节除整组墙钟时间计算，分别约 0.41 / 0.93 MB/s；此轮与一组服务器侧测试存在重叠，不用于独立推断容量上限 |
| 同账号服务器侧单连接 | 9.92 Mbps | 9.89 Mbps | 在新入口本机经严格 TLS、Nginx、WireGuard、相同美国 02 后端及账号访问同一目标；上传 16 MiB，下载 8 MiB，避开本机到入口公网段，串行独立复测 |

前两轮本机单连接上传的 TLS 建立耗时分别约 7.87 / 1.67 s；仅扣除 TLS 建立时间后约 2.29 / 8.64 Mbps，说明端到端小文件上传还明显受建连延迟影响。该扣除估计不等于持续满带宽。

另一次入口本机直接上传 8 MiB，HTTP 200、约 312.90 Mbps，证明该时刻入口到测速站上行不只 10 Mbps，但不能视为入口套餐带宽或整条代理链路容量。两次请求 16 MiB 下载被测速站返回 HTTP 403，均排除，不把错误响应字节数计为下载速度。首次服务器侧 4/8 MiB 对比与本机多连接测试重叠，最终结论使用上述独立复测和 16 MiB 上传结果。

### 瓶颈证据与限制

- **账号上限已确认。** 管理后台当前订阅对应的用户 1 编辑窗口显示限速 10 Mbps、25 GB 流量及 2027-09-17 到期；与客户端订阅及用量相符。仅查看后取消，未提交设置。`ServerService::getAvailableUsers()` 会把用户 `speed_limit` 下发节点；同账号服务器侧较大样本上传 9.92 Mbps、下载 9.89 Mbps 与该限制吻合。4 MiB 短样本上传一度高于 10 Mbps，不能据短时平均否定账号限速。
- **到新入口公网段仍有重传。** 真实下载期间，在入口采样客户端方向 TCP 443 连接；最大活跃流发送字节增量 10989676、重传字节增量 2512018，比例约 22.86%，最小 RTT 191.301 ms。该比例是重传字节相对发送字节增量，不是 ICMP 丢包率，也不定位到某一家运营商或具体路由跳点；其他后台连接可能同时存在。
- **入口到出口隧道短测健康。** 新入口到美国 02 的 WireGuard 地址 10.79.0.5，30 包全部收到，平均 2.401 ms；本机网关 25 包全部收到，平均 4.206 ms。它们不替代持续大流量、MTU 或裸宽带容量验证。
- **未发现入口资源耗尽。** 入口 CPU 负载约 0.23、可用内存约 1.3 GiB；Nginx 与 WireGuard active，网卡无错误或丢弃、队列无积压。已读 Nginx 主配置、站点及入口路由片段未发现 limit_rate / limit_conn / limit_req 指令；没有据此推断整台机器不存在其他限制。

因此当前存在两层约束：用户级 10 Mbps 是明确的速度上限；本机到入口的延迟、重传及连接开销让实际速度进一步降低。上传为零的故障在本轮有效样本中未再出现，但测试窗口内的成功不能保证长期稳定。没有单独测出运营商宽带上行和美国出口裸带宽的最大容量。

### 后续行动与交付边界

本次未调整账号或套餐限速、未切换节点、未修改 DNS / 隧道 / 防火墙 / Nginx、未重启服务。若用户要求继续提速，先明确是否调整该账号的 10 Mbps 上限，再用同样的分段方法复测；即使提高上限，到新入口的公网重传仍需处理，不能承诺提速倍数。

本次仅更新 README 与本进展记录；原有迁移任务未提交内容保持原样。文档回读、链接、`git diff --check`、工作区和暂存快照的 `python3 .agents/workflow.py verify` 通过后，使用中文文档提交并推送 master，再从 GitHub 按提交版本回读两文件。未运行 PHP 业务测试；使用 `[skip ci]`，不构建新镜像、不部署、不调整版本。仓库没有 GitHub Release / 安装包发布流程，本轮诊断文档不创建 Release；具体提交及回读终态由本次交付回复报告。

## 2026-10-17（晚间）：美国 02 节点稳定性复测

### 用户反馈与采样范围

用户要求实测当前节点稳定性。现场仍选中 Shadowrocket「美国自建｜02｜第一阶段入口」；本轮没有改节点、账号限速、代理规则、DNS、隧道或服务配置。沿用[第一阶段架构](./.agents/notes/implemented/architecture/2026-10-17-stage1-replacement.md)进行只读对照，没有新的架构取舍。

预采样为北京时间 23:05:48–23:06:42，完成 5 轮；首个超时返回 HTTP 000，记录程序对该格式处理有误而中止。保留这次真实 TLS 超时及其余样本，修正记录程序后于 23:09:13–23:14:20 重新完成 30 轮连续主测（约 307 秒）。两段之间有间隔，不把整段约 9 分钟称为持续采样。下表默认只报告完整主测；前置样本另列，不通过丢弃失败样本提高成功率。

每轮通过当前 HTTP 代理 127.0.0.1:1082 并行请求 Cloudflare trace 与 Google generate_204，并绑定物理接口 en0、固定新入口 IP 直接访问 hk.taige.us/healthz。计划间隔 10 秒，慢请求和穿插的文件传输会延后下一轮；连接超时阈值 8 秒、总请求超时阈值 15 秒。完整主测另穿插 5 组串行 1 MiB 随机上传及下载，核对 HTTP 状态和完整字节数。

### 主测结果

| 探测 | 成功 / 总数 | 成功请求耗时中位数 / P95 / 最大值 | 观察 |
| --- | --- | --- | --- |
| 当前代理 → Cloudflare | 24 / 30 | 2.91 / 6.58 / 7.41 s | 6 次连接阶段超时 |
| 当前代理 → Google | 22 / 30 | 3.59 / 7.08 / 9.00 s | 8 次连接阶段超时 |
| 物理接口 → 新入口健康检查 | 30 / 30 | 1.26 / 3.40 / 8.81 s | 全成功但建连存在明显波动 |
| 当前代理上传 1 MiB | 5 / 5 | 5.01 / 5.37 / 5.37 s | 1.56–2.15 Mbps，约 0.20–0.27 MB/s |
| 当前代理下载 1 MiB | 4 / 5 | 6.24 / 13.35 / 13.35 s | 成功样本 0.63–1.52 Mbps，约 0.08–0.19 MB/s；另一次 TLS 超时、未收到数据 |

海外小请求主测合计 **46/60 成功（76.7%），14/60 超时（23.3%）**，其中 9 次 Proxy CONNECT 超时、5 次 TLS 超时。它们是 8 秒连接阈值下的请求失败率，不是网络丢包率。两类目标各自最多连续 2 轮失败；成功请求仍出现数秒延迟。P95 使用成功样本的 nearest-rank 分位数，超时不混入延迟统计，已单独计入失败率。文件速率包括建连和响应开销，用于短传输稳定性观察，不能当作带宽上限或与前次大文件测速直接等量比较。

加上预采样，Cloudflare 28/35、Google 27/35，海外小请求累计 **55/70 成功、15 次超时**；入口健康检查 35/35，上传 6/6、下载 5/6。另有 3 次独立出口身份核对：首末均返回 192.220.36.213（LAX），中间一次超时，未计入上述小请求分母。9 次连接快照中旧入口连接均为 0，新入口连接为 63–110 条，MacPacketTunnel PID 保持 54493；这些快照不能排除快照之间发生短暂断连。

### 分段对照与归因边界

- **同账号服务器侧对照：36/36 成功。** 在新入口本机建立严格 TLS / WebSocket / VLESS 连接，经相同账号、同一 WireGuard 隧道与美国 02 后端请求相同目标，绕过用户到入口的公网段。Cloudflare 18/18，耗时中位数 0.149 s、最大 1.150 s；Google 18/18，中位数 0.142 s、最大 0.158 s。对照使用临时 Python 诊断客户端，不等同于 Shadowrocket 实现；它支持后半段当时可用，不能单独排除本地客户端问题。仅传输小响应，与本机测试部分重叠，不用于推断吞吐上限。
- **入口到出口隧道：300/300，0% 丢包。** 入口 ping 10.79.0.5 约 5 分钟，RTT 最小 / 平均 / 最大为 0.732 / 1.631 / 25.694 ms。结束时 Nginx、wg-quick@wg-vpn-stage1 均 active，负载 0.06 / 0.10 / 0.09。
- **本地网关：300/300，0% 丢包，但有抖动。** 网关 192.168.5.1 的 RTT 平均 19.785 ms、中位数 3.754 ms、P95 86.095 ms、最大 344.522 ms；39 个样本超过 50 ms、10 个超过 100 ms。因此本地 Wi-Fi / 网关侧也需对照，不能把全部慢请求直接归因跨境线路。该 ICMP 测试与主测只有部分时间重叠。
- **入口 TCP 重传仍存在。** 13 秒采样中，一个活跃 TCP 443 流发送字节增量 390398、重传字节增量 70521，比例 18.06%，最小 RTT 191 ms。该采样未按本机公网源 IP 过滤，可能包含其他后台流量，只作为辅助证据；后续尝试增加源 IP 过滤时 SSH 会话建立失败，没有有效补充样本。重传字节比例不等于包丢失率。

当前连接可用但不稳定，不能称为修复完成。证据将重点收窄到用户本地网络、Shadowrocket 处理以及本机到新入口的公网段；美国 02 后端与入口到出口隧道在这些短测中表现正常，尚未精确区分客户端、Wi-Fi 或运营商路径。前次确认的 10 Mbps 账号上限解释吞吐上限，本次没有重查或修改该设置，不能用它单独解释上述连接阶段超时。

### 后续与交付边界

下一步优先在保持同一节点和测试端点的条件下，用有线连接或手机热点做本机对照；若本地网关变稳而代理仍超时，再比较不同入口或用独立诊断客户端区分 Shadowrocket 与公网路径。当前没有执行网络切换、生产修改、客户端重连或长期监控，也不根据短测承诺全天稳定。

本轮只更新 README 和本记录，保留其他任务的未提交内容。回读、相对链接、`git diff --check`、当前工作区及暂存快照的 `python3 .agents/workflow.py verify` 通过后，中文提交并推送 master，再按该提交从 GitHub 回读两文件核对。未运行业务测试、未构建或部署新镜像；文档提交使用 `[skip ci]`，不更新应用版本或创建 GitHub Release。具体提交、推送与回读终态由交付回复报告。

## 2026-10-18：节点稳定性监控覆盖核对

用户询问用户使用这些节点时如何测量稳定性，以及是否已经存在相关监控。本次核对仓库实现、管理后台实时页面、新入口的运行服务与定时任务，并查看已存在的独立监控页面；未执行配置修改或故障告警发送。现有拓扑继续见[第一阶段运维](./docs/zh-CN/installation/vpn-stage1.md)和[架构笔记](./.agents/notes/implemented/architecture/2026-10-17-stage1-replacement.md)。

### 已有能力和实际覆盖

- **Xboard 服务器监控正在上报。** 现场后台显示 15 条服务器记录、14 台在线、1 台 Windows 已禁用，承载 17 个后端节点；两页列表均已检查，新入口 143.203.200.5 不在其中。美国 02 服务器详情显示最新心跳、CPU、内存、磁盘、实时收发速率，以及 1h / 6h / 12h / 24h 负载趋势入口。资源数值是当时快照，不代表长期水平。
- **资源历史不是用户访问成功率。** [机器上报控制器](./app/Http/Controllers/V2/Server/MachineController.php)保存 CPU / 内存 / 磁盘 / 可选网络速率历史，并按概率触发清理 24 小时以前的数据；[管理控制器](./app/Http/Controllers/V2/Admin/Server/MachineController.php)提供 1–24 小时查询。未发现这些接口采集每条公开节点的端到端请求失败率、TLS 耗时或文件传输完成率。网络速率是当前使用量，不是用户可获得的最大上下行速度。
- **在线标志存在入口盲区。** [Server 模型](./app/Models/Server.php)以 300 秒内的心跳 / 流量推送判断状态；公开子节点的 last_check_at、last_push_at、在线人数和指标读取 parent_id 对应后端。现场节点管理也显示美国 02 公开节点经 hk.taige.us:443 关联 192.220.36.213:31443 的隐藏后端。因此后端在线不能证明用户到公共入口正常，也不能覆盖 TLS / WebSocket / WireGuard 全路径。
- **掉线通知代码存在，但运行闭环未证实。** [CheckServer](./app/Console/Commands/CheckServer.php)检查非子节点，最后心跳超过 1800 秒时尝试发送管理员 Telegram 通知并清理该缓存；当前仓库 [Kernel](./app/Console/Kernel.php)没有注册 check:server，仓库其他插件、路由及部署文件的定向搜索也未发现调度调用。本轮未检查面板服务器额外 cron 或所有线上插件，未测试 Telegram 送达，不能报告自动告警已启用。
- **专属出口检查不能覆盖当前普通节点。** Kernel 注册了每分钟 dedicated:check；[DedicatedExitHealthService](./app/Services/DedicatedExitHealthService.php)通过专属出口的 SOCKS 服务访问两个出口 IP 查询端点，连续 3 次失败标为异常、连续 2 次成功恢复。其范围是 DedicatedExit 关联节点与 SOCKS 出口，不经过普通用户连接的 VLESS / WebSocket 公共入口，不能作为当前 13 条第一阶段线路的全链路监控。本轮没有调用该可能触发故障迁移的命令，也未验证专属出口线上数据与执行记录。
- **新入口未发现独立 VPN 监控任务。** 143.203.200.5 的运行服务中有 Nginx、Fail2ban、系统日志等；定时器包含 sysstat 系统采样和 certbot 续期。root crontab 无任务，/etc/cron.d 为系统维护和证书项目；对服务、常见程序目录、/opt 与 /etc/cron.d 的监控文件名检查未发现节点探针。没有因这一台机器的检查断言外部平台绝无监控；未核对所有出口机或面板额外定时任务。/healthz 仍仅是入口健康端点，不是持续监控或完整出口验证。
- **已有独立页面属于另一条业务链路。** [Flawless 流量与链路监控](https://meta-api.vip/relay-monitor/)现场显示源机器 155.103.118.155，目标业务服务器 104.168.114.150；每分钟采集资源与流量、每分钟 5 次 ICMP，保留 24 小时细粒度趋势与月流量预估。它不是 143.203.200.5 → 各 VPN 出口的监控，不能用于证明本项目节点稳定。

### 面向用户体验的建议测量方法（尚未部署）

1. 保留现有机器监控，并补齐公共入口、Nginx / TLS 证书、WireGuard 对端的资源与连通状态。它们帮助定位故障，不单独作为“节点可用”依据。
2. 在与用户接近的网络放置探针，至少从当前主要运营商开始，后续按用户分布覆盖电信、联通、移动；另保留一个服务器侧对照。使用专用监控账号逐条连接真实订阅节点，核对实际入口和预期出口，防止备用 / 自动切换掩盖坏节点。不同运营商分别统计，不能以一台海外探针代表全部用户。
3. 可先每 60 秒对每条线路访问两个独立 HTTPS 目标，记录 DNS / 连接 / TLS / 首字节 / 总耗时、超时阶段和 HTTP 状态，核对预期响应；需要 UDP 的线路增加真实 UDP DNS 验证。端点自身异常需交叉核对；按探针所在地和节点统计成功率、P50 / P95、连续失败及恢复时间，并记录“没有采样”，避免将探针失联显示为正常。
4. 每 15–30 分钟轮换少量上下行传输，校验完整字节数；独立记录账号限速、样本大小、握手耗时和流量预算，避免频繁满速测速抢占用户带宽。例：17 条线路、每条每 15 分钟各上传和下载 1 MiB，一台探针仅载荷就约 3.19 GiB/天，不能占用普通用户 25 GB 套餐后再误报节点故障。容量测速与日常存活探测分别运行。
5. 可将连续 3 轮失败作为初始故障触发、连续 2 轮成功作为恢复触发，并另报持续高延迟和低成功率；阈值应按基线、端点超时和误报情况校准。先验证故障、恢复、去重与告警送达，再称为监控上线。保存 24 小时细粒度记录和 7 / 30 天汇总，报告每个节点在不同网络上的可用性。

上述是供后续实施的测量建议，没有创建探针、购买机器、开通通知或修改生产配置。此前美国 02 本机 60 次请求中 14 次超时，而服务器侧 36 次全成功，正说明仅查看后端在线和服务器内探测会遗漏用户到入口这一段；该数字是 2026-10-17 晚间的历史测试，不作为本轮即时测速。

### 记录与交付

本次仅同步 README、能力地图和本记录，保留已有未提交工作。提交前回读新增内容、验证相对链接与锚点、执行 git diff --check，并在工作区和暂存快照运行 python3 .agents/workflow.py verify；中文提交推送 master 后按提交版本从 GitHub 回读 README 和 progress-log。未运行业务测试、未部署或修改版本，文档提交使用 [skip ci]，不创建 GitHub Release；最终提交与回读状态由交付回复报告。

## 2026-10-18：Xboard 节点质量探针实施

### 用户反馈与方案

用户要求本项目增加检测探针，并明确与此前其他监控项目无关；首个位置指定家庭 NAS。保留公开节点、权限组和原机器心跳，新建属于 Xboard 的管理页面、外部探针 API 与独立容器。既有能力核对与取舍见[决策笔记](./.agents/notes/implemented/feature/2026-10-18-node-quality-probes.md)。

探针沿指定节点执行两个严格 TLS HTTPS 请求，上传/下载需收到正确 HTTP 响应并完成指定字节。每轮结束等待 60 秒、每 30 分钟每节点各传输 256 KiB，最多并发 4 节点；重启保留测速间隔。单节点出站无 direct/selector 回退。面板显示成功率、平均/P95 耗时、上下行完成率及小样本速率、出口 IP、状态事件。入口字段是配置值，不能替代实际连接目标 IP 的证据。

API 使用独立令牌，数据库仅存哈希；禁用和轮换撤销旧访问，越界节点拒绝，重复/旧采样不改变统计。缺测、账号失效和内核不兼容独立标识；页面刷新失败时旧数据标为过期。24 小时明细、30 天小时统计通过原调度器清理。提供私有配置文件的 CLI，可创建独立非管理员监控账号（30 GiB 总量、365 天、100 Mbps），不修改日常账号、余额或套餐。告警目前是面板内事件，没有发送邮件/Telegram。

### 验证与安装阶段

- 本地 PHP 完整回归 87 项、464 条断言通过，其中探针 12 项、64 条断言；Python 探针 6 项通过，含实际 sing-box 启动、坏代理不回退直连、上传响应和字节校验、下载实际长度、跨重启测速预算。
- 本地浏览器通过原后台登录并进入新页面，核对匿名边界、空态、接口断开时保留旧数据并标记过期、明细 P95、失败/恢复记录和 390px 宽度；暗色使用同一组 CSS 变量单独验收。浏览器验收使用隔离 SQLite 与明确标记的测试数据，不是生产采样。
- NAS 使用 `/home/nanashiwang/xboard-node-probe` 独立目录；Docker 可由现有用户执行。直接拉取 GHCR 返回 EOF 后，在本机构建 linux/amd64 镜像、传到 NAS 导入，并实际运行 sing-box 1.14.3 版本检查。没有改动其他容器、系统代理、TUN 或主机路由。
- 容器根目录只读、无主机端口、去除 capabilities，设置资源上限和日志轮转。NAS 目录/镜像准备完成不等于接入成功；正式面板 API、独立账号配置及持续真实样本尚待上线验收。

### 提交与后续

本轮新增 `Node Probe Checks` CI 并沿用现有双架构镜像发布；保留原有香港入口任务脏改动，按本轮文件/文档段落单独暂存。提交前执行业务测试、语法检查、笔记验证、文档链接和 diff 检查；推送后按提交从 GitHub 回读 README 与本文件，并核对 CI 和镜像 revision。该仓库没有 GitHub Release/安装包发布流程，不新造版本发布。

本记录是实施提交时的状态：提交、CI、镜像发布和生产部署分别核验。后续持续运行需关注监控账号剩余额度、NAS 供电和网络；单点结果不能代表所有用户，短期全部成功不等于长期稳定。

### 后台看板集成与复核

用户进一步明确监控应直接放进 Xboard 管理员后台看板。首页现有看板中增加节点质量卡片，按探针位置显示通信状态、异常及待确认数量、HTTP 成功率、账号限速与剩余额度、各节点最近上下行速率。侧栏增加节点质量入口，节点历史、探针管理在后台内部对话框打开，NAS 只运行采集容器。

前端子模块为固定版本的编译产物；本仓库维护的扩展卡片挂载到该版本已有看板容器，不改写上游编译文件或 React 管理的子元素。更新管理端子模块时必须复验首页挂载、路由切换、深浅主题和明细对话框。管理 API 拒绝访问时停止重新挂载，避免循环请求。

复核补充：上传/下载失败状态必须等待传输复测成功，轻量请求成功不清除传输故障；新增回归后本地完整测试为 88 项 / 471 条断言，探针专项为 13 项 / 71 条断言。后台首页已在原管理端内验收：侧栏入口、节点直达历史、深色主题、390px 宽度以及切页返回后单一卡片均通过。首次实施提交 fdfa528 的探针 CI、笔记 CI 和双架构镜像发布已成功，后续看板集成仍以新提交构建结果为准。

### 看板交付与上线边界

- 功能提交 `fdfa528`、后台首页集成提交 `6e8d35d` 均已推送 `master`；README 与本记录已经按后者完整 SHA 从 GitHub 回读核对。
- `6e8d35d` 的 [Node Probe Checks](https://github.com/nanashiwang/Xboard/actions/runs/39057540278)、[Agent Workflow Notes](https://github.com/nanashiwang/Xboard/actions/runs/39057540263)、[双架构镜像构建发布](https://github.com/nanashiwang/Xboard/actions/runs/39057540268) 均成功。构建版本 `20261017-6e8d35d`（CI 使用 UTC 日期）；GHCR manifest `sha256:ff6228380caaa0904c57197ccec37c0a86b08c30f8b4dc361053dce1944853df` 已回读确认 linux/amd64 与 linux/arm64。未创建 GitHub Release，仓库当前以镜像发布。
- 补充浏览器验收：撤销本地测试账号管理员资格后，看板移除、监控请求被拒绝，观察期间仅发起一次请求，没有重新挂载循环；测试资格随后恢复。
- NAS 源码、Compose 与 linux/amd64 镜像已经同步；镜像内非 root 用户和 sing-box 1.14.3 实际运行通过，NAS 直连正式面板 HTTPS 返回 200。尚未放入正式探针令牌，也未启动常驻采集。
- [生产只读检查](https://github.com/nanashiwang/Xboard/actions/runs/39057851426) 成功，原面板容器运行正常；未触发 deploy。生产上线与通过浏览器创建持续访问凭据的确认已提交给用户，仍待回复。因此当前截图、上下行数值和状态事件属于隔离验收数据，不能作为生产监控已上线的证据。

## 2026-10-18：正式后台上线与 NAS 接入

用户确认上线并接入 NAS 后，创建独立监控账号 #33，非管理员/非员工、零余额、100 Mbps、30 GiB 总额度、到期 2027-10-18，保留旗舰权限组覆盖 17 个公开节点，但不绑定计费套餐。后台注册探针 #1 `nas`，位置为家庭网络 / NAS；没有修改现有用户、公开节点或路由。

[镜像构建 39058542973](https://github.com/nanashiwang/Xboard/actions/runs/39058542973) 与 [生产部署 39058983706](https://github.com/nanashiwang/Xboard/actions/runs/39058983706) 均成功。生产运行 revision 为 `12d17288e853735ae6d5b27651a6d438ecb60517`，与获确认的 `6e8d35d` 相比仅追加交付文档，应用代码相同。新增探针迁移执行 DONE，原面板容器启动 Healthy，正式浏览器已显示首页监控卡片、侧栏入口及同源明细。

NAS 接入实测发现两个安装问题：Compose 的 tmpfs 流式数组未引用含逗号的值，Docker 将 `mode=1777` 误当成另一个挂载路径；默认 Python User-Agent 又被站点 Cloudflare 返回 1010，未到达应用。探针 1.0.1 修正挂载字符串，并明确使用 `Xboard-Node-Probe/1.0.1` 客户端标识；同一 API 随即返回全部 17 条配置，无须修改站点防护、代理、TLS 或节点。新增客户端标识回归及实际 Compose 启动 CI，容器内 7 项测试通过。关联取舍与运维边界见[原决策笔记](./.agents/notes/implemented/feature/2026-10-18-node-quality-probes.md)。

NAS 当前使用 `/home/nanashiwang/xboard-node-probe`，镜像 1.0.1、重启策略 unless-stopped、私有配置 0600、非 root 运行。首批真实结果已进入正式后台，具体多轮成功率、传输样本与 CI 结果在验收完成后补记。单个位置、小载荷及短时数据不能代表全体用户或带宽容量。

连续实测中出现部分上报失败，探针 1.0.2 对网络错误、429 和 5xx 最多重试一次，保持同一采样 UUID，依靠服务端幂等避免重复统计；401/403 不重试。日志只补充错误类型和 HTTP 状态，不输出凭据或远端响应。容器内 8 项回归通过，NAS 已升级并保留原测速间隔状态。

### 生产验收结果（北京时间 2026-10-18 02:53–03:00）

- 探针 1.0.2 前三个完整轮次（02:53:46–02:57:00）覆盖 17 条线路、51 次节点采样，102 次 HTTPS 请求中 92 次成功（90.20%），上报未报错；短时样本仍有波动，不能据此承诺长期稳定或代表其他运营商。
- 后台回读全部 17 条线路的最近传输样本：上传完成 16/17，下载完成 14/17。美国 01 上下行超时，美国 02 与进阶 CF 备用下载超时；记录保留原测量时间，轻量检查成功未清除这些传输故障。标准 CF 备用因首轮上报未确认，现场补测一组 256 KiB 上下行并成功入库，额外载荷仅 512 KiB。
- 已在正式管理首页核对在线状态、异常节点及上下行结果，并从美国 01 打开真实超时、P95 和小时统计。界面显示探针 1.0.2，账号剩余约 29.99 GiB；账号额度与有效期需持续维护，系统不自动续额。
- NAS 运行代码 SHA-256 `4f92e0959d5dcc92d9e092d128445dee5df9d83f673cbf3b9a4c8ab3653187eb` 与本次源码一致，UID/GID 1000、只读根目录、无发布端口、capabilities 全部移除、unless-stopped，配置 0600。检查时无重启/无 OOM、空闲内存约 15.32 MiB；升级后保留测速间隔，前三轮未重复传输。
- NAS 发起的无凭据 agent 请求返回 401、无管理员凭据的管理请求返回 403。未关闭 Cloudflare、防火墙或 TLS 校验，未调整原有节点、套餐或客户路由。
- 修复提交 `07b5a42`、`b3915dc` 已推送 master。`b3915dc` 的 [探针检查](https://github.com/nanashiwang/Xboard/actions/runs/39060125709)（含实际 Compose 启动）、[决策笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39060125677)、[双架构镜像发布](https://github.com/nanashiwang/Xboard/actions/runs/39060125711) 均成功；GHCR manifest `sha256:32674d341a42825590138afa78ebdf038139e8916fbe83af108450dcfa7360c2` 已确认 amd64/arm64。生产面板仍为 `12d1728`，后续提交只涉及 NAS 探针、检查及文档，面板应用代码一致，未为此再次重启。
- 原有香港入口任务的未提交内容继续保留；本轮只暂存自身文件与记录段落。README 和 progress-log 按提交完整 SHA 从 GitHub 回读核对；当前仓库采用 Docker 镜像发布，无 GitHub Release/安装包流程。

## 2026-10-18：安卓 Clash Meta 下载等待日志排查

### 用户反馈与确认事实

用户使用 Android Clash Meta，Google Play 下载一直等待且速度为零；Google / YouTube 页面能打开，视频不能播放。用户反馈规则和全局模式均失败，按建议尝试 CN2 也未恢复。本次分析用户提供的约 31 秒日志（03:31:25–03:31:56），不提交原始设备日志、订阅或身份凭据。

- 136 行日志共有 41 条 Warning：38 条针对 `services.googleapis.cn:443`，匹配 `DomainSuffix/cn` 后使用 `DIRECT`，错误为 `no ip address` 或 `dns resolve failed: couldn't find ip`。
- 默认 [Clash 模板](./resources/rules/default.clash.yaml) 中 `DOMAIN-SUFFIX,cn,DIRECT` 位于 `DOMAIN-KEYWORD,google,$app_name` 前，Google 的 `.cn` 域名被通用直连规则提前匹配；模板虽配置 `+.googleapis.cn` 的 DNS 策略，但 DNS 策略不等于连接分流规则，也不能据配置文本认定手机能访问该解析器。
- 新入口服务器的系统解析、Google DoH 和 Cloudflare DoH 对 `services.googleapis.cn` 均返回有效 A 记录，两个 DoH 状态均为 0；支持手机所用解析路径存在异常，不支持该域名全球无记录的判断。尚未取得手机完整生效 DNS 配置，不能精确归因某个解析器。
- 其余 3 条 Warning：访问 `connectivitycheck.gstatic.com` 时连接 `hk.taige.us:443` 超时 1 次；访问 NTP 时建立 VLESS UDP 客户端超时 2 次。UDP 错误发生于客户端建立阶段，不能直接认定 QUIC 或 UDP 转发不支持。
- 日志中的代理成功建连记录均显示「美国自建｜01｜第一阶段入口」，并有多条实际规则匹配；没有 GLOBAL / CN2 记录。本文件不能验证用户此前另一轮全局 / CN2 测试的执行状态，也不否定其反馈。
- 本片段没有 `googlevideo`、`gvt1` 或 `gvt2` 请求，无法确认视频和应用包下载连接具体卡在哪一环。广告域名的 REJECT 命中不单独作为下载失败证据。

### 同期独立对照

新入口 Nginx、防火墙、WireGuard 为 active，13 个对端最近握手均在约 126 秒内；服务状态不代替客户端验收。正式 NAS 看板 03:24 左右显示最近统计 664/734 次 HTTP 成功（约 90.5%），部分节点波动；该位置与手机网络不等同。

本机绑定 en0、固定新入口 IP、严格 TLS，通过临时 VLESS / WebSocket 诊断客户端分别走美国 02 与 CN2：两条线路各从 `dl.google.com` 返回 HTTP 206 和完整 262144 字节，用时约 2.16 / 2.18 秒；美国 02 的 Cloudflare 256 KiB 下载返回 HTTP 200 且完整，约 2.29 秒；CN2 同一 Cloudflare 测试建连约 12.20 秒超时。临时诊断不改变系统代理或节点配置，测试数据只在内存中接收。以上支持下载链路并非全断，但不等于手机、Google Play 应用包或视频 CDN 已恢复，也不证明持续带宽容量。

### 修复方向与交付边界

先修正 Google `.cn` 域名相对于通用 `.cn` 直连的优先级，并核对实际下发模板和手机 DNS 解析器的可达性；规则修正本身不能替代 DNS 及入口稳定性验证。随后重新导入 / 更新订阅，核对实际模式与节点，采集一次真正的视频播放 / Play 下载请求，以域名、命中策略、节点及错误阶段验收。沿用[入口架构](./.agents/notes/implemented/architecture/2026-10-17-stage1-replacement.md)，本次没有新的架构决策。

本轮仅保存诊断摘要，不修改业务代码、线上订阅模板、DNS、节点或防火墙，不声称已修复。README 与本记录进行本地回读、相对链接和工作区 / 暂存快照校验；仅提交本轮记录并推送 master，原有迁移文档改动保留，推送后从 GitHub 按提交回读两文件。文档提交使用 `[skip ci]`，不运行业务构建、部署或版本发布；仓库无 GitHub Release / 安装包流程，本次不创建版本。最终检查、commit、push 和回读结果由交付回复报告。

## 2026-10-18：Clash Meta Google 分流与代理 DNS 修复

用户授权修改正式订阅模板。线上后台回读确认原 Clash Meta 内容与仓库共享默认模板一致，备份后只更新 Clash Meta；未改变节点身份、权限、TLS 校验或服务端路由。决策见[修复笔记](./.agents/notes/implemented/bug-fix/2026-10-18-clashmeta-google-dns.md)。

### 变更与取舍

- 新增独立 [default.clashmeta.yaml](./resources/rules/default.clashmeta.yaml)，新安装的种子数据使用该文件；保留 custom.clashmeta / custom.clash 优先级，已有数据库模板不自动覆盖，原 Clash / Stash 默认文件不改。
- Google API、视频与下载域名置于宽泛中国直连规则前；境外 nameserver-policy 与 fallback 使用 Cloudflare / Google 两个 HTTPS DNS，通过 `$app_name` 策略组查询。节点域名使用独立国内 DoH，避免依赖尚未建立的代理。
- 已有站点通过后台订阅模板编辑器保存，刷新回读内容与候选一致（编辑器省略末尾换行）；重新下载订阅确认 DNS 占位符已替换为真实组名，规则优先级生效。前后 17 个代理定义及全部策略组内容一致。

### 验证结果与限制

- PHP 8.2 容器执行 ClashMetaTemplateTest 与 SubscriptionNamesTest：10 测试、129 断言通过；覆盖新安装模板、实际协议序列化、国内直连、Google 规则以及自定义模板与其他客户端保留。
- 官方 Mihomo 1.18.10 / 1.19.32 检查候选和实际下发订阅均通过。首次测试因本地缺少 GeoIP 数据库且自动下载超时，补齐官方数据库后重验；保留 GEOIP 规则。
- 真实内核绑定本机 en0、严格 TLS：services.googleapis.cn 与 redirector.gvt1.com 解析状态 0 并返回 A 记录；内核日志明确境外 DoH 经代理组，services.googleapis.cn 命中 googleapis.cn 代理规则。
- 实际订阅首次完整请求发生一次 hk.taige.us 建连超时；后续独立查询确认入口域名返回当前 IP。以每请求新建 HTTP 会话的方式再测美国 02 / CN2：Google 根路径均取得 HTTP 404（只验证 TLS/HTTP 可达），dl.google.com 均返回 HTTP 206 与完整 262144 字节，约 1.92 / 1.96 秒；YouTube generate_204 均返回 204，约 1.21 / 1.22 秒。测试只调整本地监听端口和网络接口，未更改系统代理。
- 用户在安卓手机更新订阅并重连后明确反馈「下载和视频都恢复」，手机 Play 下载与 YouTube 播放验收通过；间歇入口超时未据此宣称永久消失。未测速持续带宽，未重启或升级面板/节点。

### 交付状态

本地回读、差异、工作区及暂存快照决策流程检查通过；代码提交 `db666f5` 已推送 `master`，只包含本轮修改，既有香港迁移工作区改动保留。GitHub [Docker 构建](https://github.com/nanashiwang/Xboard/actions/runs/39066084418)、[探针检查](https://github.com/nanashiwang/Xboard/actions/runs/39066084422)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39066084478) 均为 success。发布镜像 `ghcr.io/nanashiwang/xboard:db666f5` 已核实含 linux/amd64 与 linux/arm64；工作流按 UTC 生成应用版本 `20261017-db666f5`。

线上模板独立保存生效并经手机验收，面板程序仍为 `20261018-12d1728`，未因镜像构建完成而部署程序或重启节点。README / progress-log 已按代码提交从 GitHub 回读，字节一致；本次手机验收和构建交付记录以 `[skip ci]` 文档提交同步，推送后再次按提交回读。仓库没有 GitHub Release / 安装包发布流程，本次无 Release 链接。

## 2026-10-18：节点质量改为后台完整页面

用户反馈仪表盘监控与侧栏节点质量重复，并要求取消大弹窗，采用与其他后台页面一致的展示。移除首页监控卡片与其轮询入口，保留侧栏「节点质量」，在现有后台主内容区展示探针和节点表；节点历史也改为页面内查看并提供返回列表。探针 API、权限、统计口径、采样与 NAS 运行配置不变。取舍见[页面简化决策](./.agents/notes/implemented/simplification/2026-10-18-node-quality-page.md)。

- 兼容固定版本管理前端的首页查询路由 `#/?page=node-quality`；旧 `#node-quality` 自动转向新入口。未改编译子模块，保留侧栏、主题、登录和其他菜单。
- 本地使用现有后台编译资源、隔离 SQLite 测试数据与 Docker PHP 环境验收：无重复卡片；完整页面及侧栏高亮；刷新、前进后退、系统配置往返、旧入口、历史返回、深浅主题、390px 窄屏通过；窄屏选择后菜单自动收起。退出测试账号后监控视图与入口均清除。测试数据不作为生产节点质量结论。
- 相关 PHP 回归通过：13 项测试、71 个断言；两份 JavaScript 语法检查、差异空白检查通过。笔记校验与 145 个本地文档链接检查通过，只暂存本次改动，保留原有香港迁移工作区文件。
- 本地精简测试库的原仪表盘统计接口出现错误提示；本次监控接口和页面加载成功。正式环境随后实际验证收入、流量、队列与节点数据正常读取，未复现本地统计提示。
- 代码提交 `586bcb0` 与长列表修正 `f09a440` 均已推送 `origin/master`；沿用双架构镜像和 Production Deploy 流程。仓库没有 GitHub Release / 安装包发布流程，本次不创建 GitHub Release。

- 首次正式部署 `586bcb0` 成功，线上收入和队列统计正常，17 条节点可读取；长列表验收发现页面根滚动问题，补充视口高度和内容区滚动边界，并在本地扩展为 17 条样本验证。历史返回改为等待 iframe 高度恢复后还原列表位置，窄屏复验通过；修正后的镜像及终态另行回读。

### 最终构建、部署与浏览器验收

- `f09a44031e6ace0c413717efa1d53917ea5515ec` 的[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39068604903)、[探针检查](https://github.com/nanashiwang/Xboard/actions/runs/39068604928)、[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39068604936)全部 success；实际镜像 `ghcr.io/nanashiwang/xboard:f09a440` 含 linux/amd64 和 linux/arm64。
- [生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39068922642) success；日志显示无待执行迁移、容器 Healthy，运行 revision 与上述提交一致。部署切换期间一次浏览器刷新遇到 502，部署后再次刷新恢复；最终页面和数据验证通过。构建版本按 runner UTC 为 `20261017-f09a440`，实际后台显示缓存版本 `20261018-f09a440`，以完整 revision 对齐。
- 正式浏览器确认仪表盘只显示原有收入、流量和队列统计；侧栏「节点质量」在后台主内容区展示，无外层或历史弹窗。NAS 探针在线，17 个节点明细入口均存在，保留真实成功率、延迟和分开的上下行检测结果；不是重新判定线路稳定性。
- 完整列表只在内容区滚动，页面标题与侧栏保持稳定；进入美国 07 历史读取 P95、状态变化和采样记录成功，返回恢复列表位置。390px 窄屏、深浅主题、登录边界、刷新和导航往返在本地真实后台壳验证；正式环境核验桌面真实数据与历史。
- README 与 progress-log 已按两个代码提交从 GitHub 回读且逐字节一致。最终验收记录使用中文 `[skip ci]` 文档提交，推送后再次回读；不重复构建同一业务代码，不将文档提交号当作生产 revision。

## 2026-10-19：自建线路接入固定出口池

用户明确选择保留固定出口分配，将现有自建节点接入出口池；每出口最多五个固定套餐账号。专属套餐与权限组均为 ID 5，原关联节点为 0；200 GB、10 Mbps、价格和总销售上限 15 保持不变。

[生产只读检查](https://github.com/nanashiwang/Xboard/actions/runs/39218295435)成功：旧五出口均停用、无分配，1 笔订单处理中；13 个去重的美国自建出口可作为池来源，香港保留公共备用。数据库显示套餐 show=false、sell=0，后续以数据库实值为准，不沿用页面开关的旧解释。NAS 探针存在，原 expected_exits 为空；接入时补齐匹配的预期 IP，不伪造健康。

实现新增共享后端引用及专属订阅别名，不改变原公共节点专属标记；全量和增量同步都按分配限制专属账号，普通用户权限保留。健康只计不同时间的监控观测，过期、错 IP、停用或路径漂移失败；现有预留、五名额和保留订单重试继续复用。配置预览/应用核对运行镜像提交，写入前备份。

PHP 8.2.33 下专属、订单支付、队列分页及探针共 84 项测试、460 个断言通过；actionlint 与运维验收脚本语法检查通过。构建、生产配置及真实代理验收待执行；尚未宣称出口恢复或订单完成。方案取舍见[接入决策](./.agents/notes/implemented/feature/2026-10-19-owned-fixed-exit-pool.md)。

首次专项 CI 在干净 checkout 中发现 storage/app 不存在，已修正为创建 0700 备份目录后再写 0600 快照，并新增干净安装回归；首个失败构建对应代码不部署。代码初版 e40909d 已推送，README / progress-log 已从 GitHub 按该提交回读一致；修正版 CI 与镜像仍待验证。

修正版 `f4f3849` 的专项 CI 和[双架构镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39220235334)成功，[生产部署](https://github.com/nanashiwang/Xboard/actions/runs/39220827392)成功。镜像 manifest 为 `sha256:ae7d006c5abd864beb7f07ac18f5423e3482974ed2357396483635603f787eb2`，README / progress-log 已按该提交从 GitHub 回读一致。[接入前基线](https://github.com/nanashiwang/Xboard/actions/runs/39219450300)确认普通账号对 13 个后端均获授权，13 次实际 HTTPS 请求均返回预期 IP。首次配置预览因容器缺少 /dev/stdin 失败，未写入配置；部署流程改用 PHP 原生 php://stdin，仍需重新预览后应用。

输入流修复 `aab063c` 经容器实读清单和 actionlint 通过；两份记录已从 GitHub 按提交回读。[重新预览](https://github.com/nanashiwang/Xboard/actions/runs/39221925218)与[正式接入](https://github.com/nanashiwang/Xboard/actions/runs/39221991414)成功，私有权限快照已保存。应用前后对比：原 34 条记录均保留原权限，新增 13 条固定订阅别名，13 个去重美国出口写入池，套餐配置完全一致；后台权限组显示 28 条关联记录（13 对前后端及香港前后端）。第一轮验收时普通账号 13/13 实际代理成功，已有 3 个出口通过健康检查，订单仍等待自动重试，因此验收如实失败；未人工改健康或订单状态。验收脚本补充香港备用实际请求及订单更新时间，等待自动开通后复验。

最终[生产验收](https://github.com/nanashiwang/Xboard/actions/runs/39222948840) success，执行脚本提交为 `377d959`，运行应用仍为已验收的 `f4f3849`。保留订单于北京时间 16:26:31 自动完成，金额仍为零，200 GB 权益到期为 2027-04-19 16:26:31；前后读取及页面均确认开通，不曾手改状态或重放完成订单。订阅恰有一个固定美国出口和香港备用；实际固定出口 IP 匹配分配，其他 12 个池内后端均拒绝该固定账号；香港备用实际请求成功。普通账号仍获 13/13 原后端授权，13/13 真实 HTTPS 请求成功。验收快照中 8/13 出口健康、一个出口占用一个名额，另五个等待连续监测；不强制放行，不能把瞬时连通视为持续健康。长期稳定性与全国各运营商体验不在本次验收范围。

生产权限快照保留在容器持久目录 `storage/app/owned-fixed-20261019-162002-3603358e.json`（0600）；若需回退旧镜像，先恢复本次增加的专属组权限并停用别名，避免旧授权逻辑扩大固定账号访问范围。最终业务实现、能力地图、运维说明及决策笔记均已更新；沿用 GHCR 发布，无独立 GitHub Release 流程。

## 2026-10-19：线上作业失败与专属订单排查

用户明确指出正式仪表盘的「作业详情 → 7日报错数量」。页面异步加载前短暂显示 0，不是最终结果；等待数据返回后，本轮观察到计数 798，且持续增加。最近可见任务为 `order_handle / OrderHandleJob`，每分钟重复报 `DedicatedExitService::activate` 的“专属出口暂不可用，订单已保留，恢复后自动开通”。

抽查任务数据追到同一笔人工分配订单：2026-10-18 22:07 创建，专属套餐半年付，现金、余额、优惠、折抵和退回金额均为零，回调来源为人工操作，一直处于开通中。用户当前订阅已过期。专属套餐页面仍存在；未据普通节点在线状态推断专属出口可交付。具体订单和用户标识不写入公共仓库。

### 原因与修复

- `check:order` 每分钟重投待支付/开通中订单，单个作业又尝试三次；出口不可用时开通事务回滚，因此会反复累计失败记录，报错数量不等于失败用户数或独立订单数。
- 用户端购单已在事务内预留专属出口；后台 `order/assign` 原先绕过预留。现复用同一服务，无容量或无健康出口时回滚订单，零元人工分配也不能跳过；管理员自定义金额、周期与原续费绑定仍保留。
- 失败详情原先仅获取 Horizon 前 50 条再切片，导致后续页面为空。改为按索引读取目标页，每页最多 100 条、至多两块，不清空历史错误。
- 用户明确选择“保留订单，等专属出口恢复”。针对已识别的出口不可用，保留开通中状态，记录原因与下次尝试时间，按 5 分钟间隔自动重试；其他异常仍失败。缓存只控制频率，持久化订单保留恢复依据；不取消、不换套餐、不退款，不清空历史失败。
- 实现边界、替代方案与剩余风险见[决策笔记](./.agents/notes/implemented/bug-fix/2026-10-19-dedicated-admin-order-failures.md)。

### 验证与交付边界

PHP 8.2.33 下专属并发、订单/支付和失败分页共 **55 项测试、276 个断言通过**，含等待期间不发权益、恢复自动开通及重复执行幂等、调度冷却、其他异常保留和待支付取消；新增 Order Queue Checks 自动执行这些检查，笔记结构和差异空白检查通过。生产后台读取验证了真实失败明细、订单来源/金额及当前用户状态；初始服务器直连 SSH 超时，未据终端提交命令声称原始文件日志已取得。

本地 testing 日志另有 Redis/临时 SQLite 环境报错，与本次线上订单异常分开处理；未把最初的本地统计服务修改混入本次提交。最初排查时生产版本为 `20261019-2b8c615`；构建期间刷新已显示其他任务部署的 `20261019-c00e753`，失败计数 814，仍未包含本次订单修复。本轮未部署、重启、删除失败记录或改变用户权益。仓库沿用 GHCR 双架构镜像，无 GitHub Release / 安装包发布流程。

代码提交 `5d656886f6a95d8e3b3638b7c0716e231e006ec9` 已推送 `origin/master`。[订单检查](https://github.com/nanashiwang/Xboard/actions/runs/39196263271)再次确认 55 项 / 276 断言通过，[邮件检查](https://github.com/nanashiwang/Xboard/actions/runs/39196263247)、[节点探针检查](https://github.com/nanashiwang/Xboard/actions/runs/39196263257)与[笔记门禁](https://github.com/nanashiwang/Xboard/actions/runs/39196263303)均 success；[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39196263267) success。GHCR `5d65688` 的 amd64 / arm64 manifest 已回读，digest 为 `sha256:596d18b6a55802a1a34f966ca1107842fd57a76069ebfce821c29c8ae724ebea`。README 与 progress-log 已从 GitHub 按该代码提交回读并逐字节一致；交付记录使用独立 `[skip ci]` 文档提交，生产部署和出口恢复后的真实开通验收仍待执行。

用户随后明确授权“现在部署并核验”。首次用完整代码 SHA 触发工作流被 GitHub 以 HTTP 422 拒绝，未执行远端操作。部署流程补充可选完整 image_revision，以便从 master 启动并核验已发布的指定镜像；SSH 前校验格式，原有迁移前镜像一致性检查继续保留。无需创建部署分支/标签，也不为文档提交重建应用镜像。actionlint、18 项运维测试、6 个目标提交号格式用例、笔记与差异检查通过；该流程改动使用 `[skip ci]` 提交，不改变已验收应用镜像。

部署流程提交 `4bd3fa1` 后，[首次部署](https://github.com/nanashiwang/Xboard/actions/runs/39207057769)成功，运行 OCI revision 为 `5d65688`。启动阶段短暂 502，随后后台恢复；部署前失败计数为 943。页面却显示 `20261019-058fd4c`，追踪到原 Dockerfile 构建时另行 clone master，058fd4c 相较 5d65688 仅增加文档。为避免未来混入未验收业务代码，构建新增 SOURCE_COMMIT，由 CI 传入完整 SHA，checkout 后强制核对 HEAD，再处理子模块。最终镜像、页面版本及跨重试间隔的订单验证待补记。

构建修复通过 actionlint（同时将原先在使用后才生成的版本元数据提前）、真实临时 Git 仓库的分支前进/提交锁定测试及非法 SHA 拒绝测试、笔记与差异检查。订单业务代码保持已通过的 55 项测试版本；新版应用镜像由主线 CI 重新构建发布。

### 最终生产验收（北京时间 2026-10-19 14:06 起）

- 部署参数提交 `4bd3fa1` 的[运维 CI](https://github.com/nanashiwang/Xboard/actions/runs/39207123893) success；构建修复提交 `9d6cf40331793bf1eaef3a5f53df4c4deef5aefb` 已推送 master，[镜像构建](https://github.com/nanashiwang/Xboard/actions/runs/39207429478)及[笔记检查](https://github.com/nanashiwang/Xboard/actions/runs/39207429644)均 success。amd64/arm64 构建日志都确认 HEAD 为 9d6cf40；manifest digest `sha256:60449496b7da710c3a32b74cfe2cc3fc29cba9da04557793f8b92e15e663cb97` 已回读。
- [最终部署](https://github.com/nanashiwang/Xboard/actions/runs/39207867717) success。14:05:53 容器 Healthy，运行镜像 revision 为 9d6cf40，14:06 正式后台显示 `20261019-9d6cf40`，与镜像一致。
- 首次修复部署于 13:56:36 完成；14:03、14:06 的刷新均显示失败计数 944，超过 10 分钟未新增，跨过 5 分钟等待间隔。最新失败仍是更新前的 13:56:20；队列正常、等待 0 秒、活跃进程 11/11。部署前 943 到最终 944 的一条发生在旧容器退出前，历史记录未清理。
- 保留的零元人工半年订单仍为开通中，套餐、金额和更新时间保持原值；失败明细第 7 页读取到 12:56 至 12:47 的 10 条记录，翻页问题已在生产验证。未伪造出口恢复、修改用户权益或主动完成订单；出口真正恢复后的开通需由正常调度处理，当前只确认等待期间不再制造重复失败。
- README/progress-log 已按代码与部署流程提交从 GitHub 回读一致。最终验收记录用独立 `[skip ci]` 提交，不再重建镜像；推送后再次回读。应用无 GitHub Release/安装包流程，最终交付为已部署的 GHCR 双架构镜像。

## 2026-10-26：卡皮巴拉授权修复与正式版

- 用户反馈：网页已确认授权，alpha.11 原生仍显示服务暂时不可用；要求下次为正式版，并核实六小时更新提醒。
- 已确认：现有 updater 持久化六小时周期，发现新版显示“更新并重启”；帮助页可立即检查。2026-10-26 读取正式更新源 HTTP 200，仍为 `0.1.0-alpha.3`，发布 GitHub Release 不代表官网分发已同步。
- 诊断提交 `b6e5240` 已推送 master，README / progress-log 已从该提交回读一致。只读运行 [40220840231](https://github.com/nanashiwang/Xboard/actions/runs/40220840231) 成功：02:06:41，alpha.11 请求在授权服务第 92 行发生 HY000 / database is locked，随即取消。错误来自兑换事务，不是钥匙串或缺少网页确认。
- 修复：授权服务最多五次完整事务重试，确认数据库事务已回滚后按 25–100ms 退避；预算用尽返回 AUTH_BROWSER_BUSY，原生仅对这一明确未提交的响应继续等待，其余通用 5xx / 网络故障不重放。版本升至 0.1.0，正式 Release 按版本后缀分类，帮助页保留已发现版本的“查看更新”入口。
- 验证：旧代码在真实文件 SQLite WAL 双连接回归中复现 HTTP 500 / database is locked；修复后 3 项并发测试 / 24 断言通过，覆盖唯一令牌、持续竞争回滚、批准保留及非并发错误。Desktop 全套 60 项 / 548 断言、前端 30 项、脚本 12 项、Rust 16 项（1 项手工钥匙串测试忽略）、前端构建与 cargo fmt 通过。没有生产下单或付款。
- 首屏复验发现开发预览仍固定旧版本，已改为读取 package.json，避免原生快照到达前短暂显示 Alpha；预览更新示例改为 0.1.1。前端 30 + 脚本 12 项与构建再次通过，浏览器正式版标记、稍后关闭、帮助页查看更新再打开确认通过。初次发布构建 40221515676 在发布前取消，待修正后的提交重新构建。
- 正式发布：源提交 `992dee3`，构建 [40221863894](https://github.com/nanashiwang/Xboard/actions/runs/40221863894) 四目标及 publish 全部 success，[Release 0.1.0](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.0) 的 prerelease=false，18 附件均 uploaded；发布摘要与 GitHub SHA-256 全部对应，四目标签名与索引一致（CI 已验证签名包体）。首屏修正提交 README/progress-log 从 GitHub 回读一致。
- 后端部署：[40222006066](https://github.com/nanashiwang/Xboard/actions/runs/40222006066) 成功；在线备份 `/root/xboard-backups/deploy/before-deploy-o2keop3_.sqlite`，容器 Healthy，运行 revision 确认为 `dfb7cc887ceda1edfa2225fea980d56f6703ab5d`。
- 原生真实授权：02:42 官网显示授权完成，当前已安装 alpha.11 的弹窗自动关闭，首页显示已登录并同步真实套餐流量；此前锁竞争错误已修复。未连接系统代理或创建订单。期间另有直连 TLS 偶发超时，区分于数据库故障。
- 分发准备：正式下载清单使用已发布附件的实际大小与摘要，索引仍置于最后；下载页版本与标签、教程更新为正式版。修改后 Desktop 60 项 / 548 断言及下载/教程同步 8 项通过。后续官网分发同步、下载页上线与本机升级均已完成，证据如下。
- 分发上线：[40222704172](https://github.com/nanashiwang/Xboard/actions/runs/40222704172) 完整校验 12 个正式版文件，最后原子替换索引；客户端源站索引实际返回 0.1.0，字节 SHA-256 与发布附件相同。5 种安装包均 HTTP 206 / 128 字节 Range / 总大小正确；四目标签名索引对应，11 个源码及小附件本地完整下载校验，源码及标签精确对应 992dee3。
- 教程：[40222817161](https://github.com/nanashiwang/Xboard/actions/runs/40222817161) 仅更新文章 5，保留其他字段与文章，并生成原文备份。下载页服务部署 [40223215645](https://github.com/nanashiwang/Xboard/actions/runs/40223215645) 使用在线 SQLite 备份 `/root/xboard-backups/deploy/before-deploy-0p6g7qa6.sqlite`，生产最终 revision `2ebf3281b0bb085f2e2e025ace3bc4779b851ebd`、容器 Healthy；官网浏览器显示 0.1.0 正式版和正确五包入口，Blade 编译通过。
- 本机更新：已登录、未连接的 alpha.11 点击立即检查，真实弹窗显示 alpha.11 → 0.1.0；点击更新并重启完成下载/验签/安装/重启。/Applications/Capybara.app 的 CFBundleShortVersionString=0.1.0，codesign --verify --deep --strict 通过。旧应用副本保留在 /tmp/capybara-stable-20261026/Capybara-alpha11-before-update.app。原六小时持久化时钟保留；0.1.0 手动检查返回已是最新版本。
- 正式版账号验收：网页显式授权后客户端完成登录并同步套餐流量；正常退出重开自动恢复账号，无钥匙串密码框。套餐页真实加载 5 个套餐及当前套餐/余额；未下单、未付款、未建立代理连接。客户端停留已登录首页。正式/浅色/深色 760px 更新入口模拟验收通过，模拟画面不冒充真实更新。
- 最终发布与上线代码为客户端 `992dee3`、官网及后端 `2ebf328`，均已推送 master；其 README/progress-log 已按提交从 GitHub 回读一致。此次收尾记录仅补充验证，不新建版本；香港入口/TUN 的既有脏改动未混入。
- 依据：[浏览器授权决定](.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)、[更新决定](.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)。


## 2026-11-13：线上支付手续费只读核验

用户询问充值/支付时是否仍收手续费。北京时间 11:31 起经已校验主机公钥的 SSH 读取生产容器，运行 revision 为 1839948d38f9bffeac4b59db138c1c51bfc2dece。数据库读取使用 SQLite query_only；未输出密钥、客户身份或订单号，未创建订单、付款或修改配置。

- 当前启用「微信 / 银行卡（Raymi）」StripeCheckout；支付宝停用，两通道面板固定及比例手续费均为零。最近 10 笔已支付/已折抵订单的 handling_amount 均为空，但这仅说明没有面板附加手续费。
- 继续核对运行插件及配置，美元报价仍含成本：currency=usd、exchange_rate=6.7075、cost_percent=4.4、cost_fixed_usd=0.30。实际公式为 `(人民币金额 / 6.7075 + 0.30) / (1 - 0.044)`，向上取整到美分；并非单纯在人民币金额上加 4.4%。
- 最近五条已支付报价与上述参数一致，包含 ¥32 → $5.31、¥9.90 → $1.86、¥6 → $1.25、¥14.90 → $2.64。结论：最终美元售价仍包含支付成本，面板字段为零不等于没有加价。发卡行实际换汇或账单费用未核验。
- 本次为现状核查，无新方案取舍，不新增决策笔记。仅更新说明，执行工作流、链接及差异检查；不运行应用构建、不部署、不新建 Release，生产版本保持原值。用户未要求取消费用，后续是否调整等待明确需求。
- 本记录按项目约定单独中文提交并推送 master；推送及 GitHub 精确提交回读终态以本次交付报告为准。原有暂存与未暂存改动保留，不纳入本次提交。


## 2026-11-13：取消支付加价并按人民币标价收款

用户明确要求“不用增加手续费，显示多少就是多少”，覆盖上一段只读核验后的旧政策。复用现有 CNY 分支，未修改应用代码或商户级配置；取舍见[实施决定](./.agents/notes/implemented/feature/2026-11-13-checkout-no-surcharge.md)。

- 本地 PHP 8.2.33 隔离禁网容器 Payments 21 项/95 断言通过；运维 PHP 语法通过。宿主无 PHP，未把宿主命令失败当作测试通过。
- 切换前以当前商户/支付配置创建 CNY 990 分验证收银台成功，可用 card/link/wechat_pay、automatic_tax=false，随即过期，未付款。
- 北京时间 11:59:22，[运维脚本](./.docker/production/checkout-no-surcharge.php)回读确认 channel 2：currency=cny、cost_percent=0、cost_fixed_usd=0.00、固定/比例手续费=0；自动换汇关闭。完整通道配置备份在生产 `/www/storage/app/backups/checkout-no-surcharge-20261113/payment-20261113-115921-763034bb.json`，目录 0700、文件 0600，内容不入仓库。
- 实际运行 PaymentService 的隔离请求验证 ¥9.90 → CNY 990 分、¥32 → CNY 3200 分；随后通过生产真实 PaymentService 创建收银台，Stripe 返回 cny/990、微信和银行卡可用，立即过期。没有创建站内客户订单、实际付款或开通权益，未宣称已验证最终到账。
- 当前项目旧未付款 USD Checkout 在切换前后均为 0，没有需要关闭的客户链接；其他项目与历史已支付报价未改。旧美元商品与报价作为历史保留，不作为当前价目使用；手续费由商户承担，发卡行独立费用未核验。
- 工作流、文档链接及差异检查后，仅本任务文件中文提交推送 master，并按精确 SHA 从 GitHub 回读 README/progress-log。原暂存/未暂存工作保留。生产运行 revision 仍为 1839948；仅配置生效，无应用构建/部署、新版本或 Release。提交和回读终态见本次交付。


## 2026-11-16：taige 支付宝账户接入核验

用户要求接入 acct_1UGbyu1DvmJXrFlV / pmc_1UGbzR1DvmJXrFlVLsBXHPnq。正式 API 确认 taige（raymi labs）支付宝可用、微信不可用；选择独立通道，保留 Raymi 微信/银行卡，继续人民币原价、零附加费。取舍见[实施决定](./.agents/notes/implemented/feature/2026-11-16-taige-alipay-channel.md)。

- 只读核验 [43801765868](https://github.com/nanashiwang/Xboard/actions/runs/43801765868) 确认原通道 2 为 Raymi，旧 taige 回调错误地指向同一通道。完整备份检查 [43802313152](https://github.com/nanashiwang/Xboard/actions/runs/43802313152) 检查 58 个项目文件，仅找到 Raymi 凭据。
- 用户完成 Stripe 重新授权，创建 Xboard taige Alipay 受限密钥（三项权限：Checkout 写、支付配置读、Webhook 写），并明确批准保存到 GitHub 加密 Secret XBOARD_TAIGE_STRIPE_KEY 及本站服务器。
- `7412dc2` 已提交并推送 master；README/progress-log 从 GitHub 精确 SHA 回读与本地 Git blob 一致。生产[接入 43816465969](https://github.com/nanashiwang/Xboard/actions/runs/43816465969) 于北京时间 14:24 成功：新增并启用通道 3「支付宝（taige）」，uuid 9c6bc4e15d688363，独立端点 we_1UcJKi1DvmJXrFlV4oqriAnb。原通道快照完全一致。
- 实际生产 PaymentService 创建 CNY 990/3200 收银台，指定 PMC、支付宝和关闭自动换汇检查通过；两个验证会话均过期，未创建本地订单或付款。公开回调正确签名返回 success，错误签名拒绝。之后[只读回读 43816611823](https://github.com/nanashiwang/Xboard/actions/runs/43816611823)成功。
- 服务器配置备份保存在 storage/app/backups/taige-alipay-20261116/，目录 0700、文件 0600；工作流临时凭据包清理完毕。旧回调和其他项目不改，脚本支持恢复；校验失败停用本次启用通道。
- 本地 PHP 8.2.33 禁网 Payments 25 项/114 断言、PHP 语法、工作流 YAML/Shell 和笔记门禁通过。GitHub Agent Workflow Notes 与 Order Queue Checks 对 7412dc2 均成功。自动镜像构建 43816446620 在本记录提交前仍运行，不据此宣称镜像发布成功；生产实际仍用 revision 1839948，本次仅写入支付配置，无应用重启或镜像部署。
- 真实付款、订单开通和到账仍未验证。此项不改客户端版本、不创建 GitHub Release；此前 9534bb2 的 Docker Build and Publish 43802875178 已成功。本次收尾文档的提交、构建和远程回读结果另于最终交付中报告。


## 2026-11-16：taige 微信支付人工复核

用户要求在刚接入支付宝的 taige 账户开通微信支付，并明确授权向 Stripe 官方支持发送资格咨询、继续人工跟进。

- 实际 Dashboard 支付配置显示微信支付「不符合资格」，详情和行操作没有启用或申请入口。支持助手报告 wechatpay_payments 受限；该报告不作为最终人工拒绝原因。
- 查到 Stripe 2026-10-05 历史通知，正文说明因未收到补充业务信息而停用微信支付，旧信中的 48–72 小时是当时提交资料后的预计审核时间，不是本次工单时效。
- 实际打开旧补件入口后跳转至账户状态，任务页面显示「已提交 → 审核中 → 已关闭——已拒绝」，并提示账户无法启用微信支付；无重新提交按钮。已将历史通知和失效入口情况告知人工客服。
- 人工客服 Soon 已建立邮件工单，转交相关团队排查，并通过账户绑定邮箱回复。已要求确认能否重新开启复核、具体拒绝原因和所需材料；客服明确当前暂时无需补充材料，团队先排查再邮件联系；未提供预计首次回复时间。在线会话已结束，后续通过邮件工单处理。未声称已批准、已恢复或已完成新补件。工单编号保留在当前用户会话，不将邮箱或完整支持对话写入仓库。
- 当前生产支付配置、账户业务资料和原有回调均未更改；Raymi 微信支付及 taige 支付宝保持已启用状态。后续应根据 Stripe 人工回复补充真实资料，获得资格后再验证 Checkout 包含微信支付。
- 本次仅同步核查事实和待办，执行笔记门禁、文档链接及差异检查，不重复运行无关业务测试；中文提交推送 master 后回读 README/progress-log，并核实自动构建。无版本升级、GitHub Release 或生产部署。前次收尾 2fb5268 的 Docker Build and Publish 43816962162 已成功。


## 2026-11-16：客户端配置完整性排查

- 用户反馈分流页出现“配置完整性校验失败，请重试”。定位 Account::config：成功响应正文超过 4 MiB，或 ETag 去引号后不等于正文 SHA-256，返回该提示；已知 Content-Length 超限另报“配置过大”。前两句是静态模式说明。
- 服务端 ClientConfigService 对正文求 SHA-256，ClientController 使用带引号 ETag。客户端只去引号，不能识别 W/ 前缀；这是可疑兼容边界，尚无现场响应证明。缺失摘要头或正文变化也可能命中相同提示。
- 本机禁用代理请求 capybarago.uk 与 app.capybarahub.fyi 的公开 health，均 HTTP 200/application/json；未读取登录凭据或下载真实账号配置，不据此宣称故障已修复。
- 本地 Rust manual_subscription_update_fetches_verified_content_even_before_due 精确回归通过（1 项），验证正确摘要接受、错误摘要不应用。PHP 测试未运行成功，PATH 无 php。没有修改业务代码、版本或生产配置，没有触发 Actions、构建或 Release。
- 后续需要客户端系统、版本、触发步骤及故障请求的脱敏摘要信息；尚未确定根因。沿用[桌面配置校验决定](./.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)，不改变协议或绕过校验。文档检查、提交推送和 GitHub 回读结果由本次回复报告。

- 用户补充系统为 macOS。本机 /Applications/Capybara.app 为 0.1.13，进程路径及项目构建包 Info.plist、窗口均确认正在运行 0.1.14；UI 显示未登录，没有现场报错。GitHub 0.1.13 发布标签源码回读确认与 0.1.14 使用相同的 ETag/SHA-256 判断。尚需确认用户反馈是否来自本机，以及登录后自动触发还是手动更新订阅触发；未重新登录、更新安装包或改动网络设置。

<!-- proxy-workspace-20261118:start -->
## 2026-11-18：家宽代理预览与双协议端点

用户先提供代理详情/概览截图，选择先完成三页可交互设计预览；确认同IP十账号模式，要求主界面按“家宽固定IP”呈现、不强调端口拆分。随后追加真实服务器配置，提供两台访问方式并明确每台十组、共二十组、同端口SOCKS5/HTTP、每端点最高100 Mbps。

- 预览：独立目录[proxy-workspace](./docs/previews/proxy-workspace/README.md)，沿用卡皮巴拉品牌和浅蓝界面；概览筛选/排序/搜索/导出，详情协议选择/密码/续费/用量，客户端端点选择及连接失败场景。使用保留地址和虚构密码，真实订单、账号和系统代理未接入。见[界面笔记](./.agents/notes/implemented/feature/2026-11-18-residential-proxy-workspace.md)。
- 现场：216.36.108.173为当前美国10、机器12、固定出口14；192.204.56.29为历史七云节点。SSH验证后两台Ubuntu24.04/amd64均以各自IP出网；216已有sing-box8080与Xboard31443，192已有sing-box1080及原服务，新建端口与原端口分离。216主机指纹首次按用户明确提供目标登记；192沿用已知主机密钥，没有覆盖变化的密钥。
- 部署：官方GOST3.3.3归档/二进制SHA256核对，每台20001–20010固定TCP转发至127.0.0.1:21001–21010新sing-box mixed认证；独立随机账号密码、每端点上下行分别12,500,000B/s，无累计配额。新服务独立账号/配置，保留原程序和权益；192仅新增本IP端口范围的UFW规则，独立UID输出规则隔离管理网。私密交付清单权限0600。参见[部署决定](./.agents/notes/implemented/architecture/2026-11-18-dual-protocol-proxy-endpoints.md)与[运维说明](./.docker/proxy-endpoints/README.md)。
- 排查与修复：早期新服务启动因umask导致目录不可遍历，后续sing-box因沙箱未允许AF_NETLINK无法订阅路由；已分别显式chmod、补充地址族。安装器增加服务账号读/执行与双服务状态/回环监听检查。原服务未重启。HTTP私网拒绝响应原被验收脚本误判，改用curl --fail后全量复验；没有以端口监听代替功能验收。
- 本地检查：JS语法、Python编译、笔记树/格式/相对链接通过。Playwright验证1440桌面及390/320/760/1180三页无页面横向溢出；真实剪贴板内容与协议匹配、导出确认、重置后凭据变化、名称转义、模拟购买待开通、日历月续费、未开通禁用及客户端正常/失败/空列表均通过。没有正式前端构建或原生安装包变更。
- 端点验收：两台服务器本机各10/10；独立入口143.203.200.5公网20/20，每组13项、合计260项全部通过（双协议HTTPS及普通HTTP出口、匿名/错误/跨端点拒绝、SOCKS4/原始TLS/私网拒绝）。[脱敏快照](./.docker/proxy-endpoints/acceptance-20261118.json)不含认证信息。Mac公网直连复测216为7/10、192为3/10，存在连接/握手与上游请求超时，不作为国内稳定性通过依据。
- 限速/重启：Mac与Linux固定程序四连接低额度合计限速实测约7.02/7.04秒，区分每连接与跨端点共享错误；每端点100Mbps配置已核对，但未做全天满载或十端点同时跑满1Gbps保证。两台仅重启新服务后再次各10/10，凭据SHA不变，旧xboard-node/sing-box/nginx进程与受检配置摘要对照部署前一致。
- GitHub Actions：[只读管理元数据检查44158417330](https://github.com/nanashiwang/Xboard/actions/runs/44158417330)成功；[原线路回归44163134143](https://github.com/nanashiwang/Xboard/actions/runs/44163134143)整体失败，#322/323/324/354/356/358的HTTPS、出口及UDP通过，#325香港和#392拓展失败。相关美国10原链路通过；未处置无关两条线路，未把全站作业写为成功。

后续：把端点库存、真实39元订单、每端点有效期/到期撤权、密码轮换、用量与健康接口接入官网和原生客户端；另需真实用户网络稳定性和带宽成本验收。当前端点属于运维预配置，不能宣称用户支付后已自动交付。

本次中文提交只含本任务预览/脚本/笔记/记录，原有已暂存和未提交改动保留。提交前执行工作区与独立提交快照检查；推送master后按精确SHA从GitHub回读README/progress-log。提交/推送及回读最终状态由交付回复报告。此轮为静态预览与独立服务运维，应用和客户端版本未改（客户端0.1.14），未构建新应用镜像、安装包或GitHub Release。
<!-- proxy-workspace-20261118:end -->
<!-- local-review-20261118 -->
## 2026-11-18：本地完整体验环境

用户要求在本地完整体验项目。复用 Docker PHP 运行时，在仓库外创建源码快照与独立 SQLite 数据库，启动仅监听 127.0.0.1:8088 的官网/后台、独立 Redis 与 Horizon，补齐后台子模块静态资源并应用现有登录保持补丁。账户、套餐和余额均为测试数据，未导入生产配置或节点凭据。

验证：数据库迁移全部完成、Blade 编译成功、官网和后台 HTTP 200；用户及管理员登录、资料、套餐、订阅接口通过，模拟余额下单结算状态 3（完成），Horizon 运行。初次演示套餐默认容量为 0，已在本地数据中调整为不限库存并重验通过。桌面 TypeScript/Vite 与 Tauri macOS Apple Silicon app 构建成功，版本仍 0.1.14，保留原有未使用函数/静态运行库弃用警告，未做 Apple 公证。浏览器已确认官网、后台及 1420 客户端模拟页面显示。

原生客户端仍连接线上账号源，本地网站与客户端模拟页不是联调环境；家宽代理仍为独立预览，沿用[设计决定](./.agents/notes/implemented/feature/2026-11-18-residential-proxy-workspace.md)。真实支付和节点连接未接入。仅进行本地构建与体验，不升级版本、不发行 Release、不部署生产。工作流结构检查通过；此次文档提交与推送状态以对应 Git 提交为准，未执行新的 GitHub Actions 或 Release 验收。
<!-- /local-review-20261118 -->
<!-- proxy-sales-20261118:start -->
## 2026-11-18：家宽代理正式接入

用户明确选择完整购买、分配端点、到期停用和客户端连接后上线，撤销仅发布预览入口方案。实现及取舍见[正式接入决定](./.agents/notes/implemented/feature/2026-11-18-residential-proxy-sales.md)。官网导航已通过浏览器验证，实际本地 API 完成余额下单和开通，原订阅保留；无示例资产进入正式组件。

本地检查：PHP 172 项/1470 断言通过，1 项外部 sing-box 检查跳过；前端 78 项和脚本 17 项通过；Rust 67 项通过、1 项人工钥匙串检查忽略；节点代理固定端口、私网拒绝和租约截止检查通过。包括六买家并发抢三个端点、回调幂等、取消/迟到付款、续费月末、用户隔离及 VPN 回归。TypeScript/Vite 和网站独立静态包构建通过，工作流笔记校验通过。

客户端版本升为 0.1.15。下一步独立验证官网镜像部署、节点授权转换、两机二十端点真实出网/停用与四平台 Release/分发。当前尚未宣称生产完成，未进行真实第三方付款。新增节点 SSH 凭据仅用于授权部署，不写入源码或进展；测试账户将在验收后清理，库存验收前保持停售。
并发复跑发现 SQLite 的 SELECT FOR UPDATE 不能锁定库存，已改为事务首条语句原子递增商品版本，再读取/分配端点。修复后完整 172 项回归重新通过；此问题在本地发现，尚未部署生产。
部署前复核修正了节点安装脚本原地执行时重复复制自身文件的问题；部署错误仅记录固定错误码，避免输出凭据。云端 Residential Proxy Checks 已通过（44228493036）。
正式镜像 3c2abff 构建及迁移完成（44228484858、44229532403），但外网检查发现 502；启动诊断确认 errno=28 磁盘耗尽。两机授权程序安装完成，库存 20/已分配 0，均保持停售。首次生产验收失败且测试数据已清理（44229870307），正在清理本项目悬空镜像后恢复，不能以部署工作流成功代表上线成功。本地已验签并将 /Applications/Capybara.app 更新至 0.1.15，旧安装保存在私有备份目录。
恢复工作流 44230129737 清理本项目悬空镜像，根分区恢复 23 GB 可用，官网 /proxies HTTP 200。二次生产验收 44230468240 通过：20 端点/40 次认证 HTTPS 出网、两机错误认证拒绝、到期双协议停用、控制进程停止撤权；测试账号清理，等待 enable。客户端四平台构建全部成功，但发布步骤收到 GitHub 403（44228502527），改用已授权仓库账号发布同一批签名产物。管理脚本增加发布磁盘/HTTP 检查，20 项测试通过。
最终上线记录：两机 enable 44230740083 成功；status 44231429536 显示两机 enabled、心跳新鲜、20 总库存/0 已分配，临时节点 SSH Secrets 已移除。生产管理脚本 1.0.1 安装成功（44230910124）。[网站 Release](https://github.com/nanashiwang/Xboard/releases/tag/web-20261118-3c2abff)已发布 3 个验证附件；[客户端 Release](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.15)通过已授权账号发布，21 附件全部 uploaded，15 个分发文件的远端 digest 与本地验签产物一致。原工作流发布重试仍为 403，如实保留失败状态；未重建或替换安装包。

官网下载同步 44232286480 成功，Go current 与 Hub recovery JSON 均为 0.1.15；Cloudflare Pages 部署 f7c9f6fc-ad16-400f-8300-e54261498422，源清单 d28517b，公开下载页面已浏览器核验。分发工具 7 项、Hub 前端 8 项检查通过；[完整分发验收 44232522193](https://github.com/nanashiwang/Xboard/actions/runs/44232522193)成功下载校验全部 21 个 Release 附件、7 个 Hub 完整安装包和 2 个恢复 JSON，两条路径的四平台更新签名及服务入口签名全部通过。前述等待事项均已完成；真实第三方付款未执行，原生客户端已安装并验证入口，实际端点出网由生产测试执行。
### 家宽代理整合用户中心

用户要求将「我的代理」更名为「家宽代理」，取消进入独立页面。实现为 Vue 路由承载共用 React 组件，保留侧栏、面包屑与手机抽屉菜单；离开或停用时卸载，防止残留凭据和轮询。旧 `/proxies` 兼容跳回 `/#/proxies`。官网留白、圆角与按钮配色和主布局统一，客户端版本调整为 0.1.16。决定见[页面整合](./.agents/notes/implemented/feature/2026-11-18-proxy-panel-integration.md)。

本地 PHP 16 项/110 断言、客户端 78 项前端与 17 项脚本、宿主生命周期 4 项检查通过；浏览器完成概览、详情、仪表盘往返及 390px 手机菜单验收。额外浏览器会话测试第一次因主机没有 PHP 无法执行，改用容器 PHP 后会话、加载与宿主共 21 项检查全部通过；生产/Release 状态将在完成后更新。现有无关未提交改动保留。
上线前补充复核：离开页面后的旧请求不得触发登录跳转或清除新会话，宿主认证回调增加挂载代次检查，4 项生命周期测试复验通过。网站镜像重新构建；客户端代码未变，继续使用 3316530 的 0.1.16 构建。
客户端 0.1.16 四平台构建和自动 Release 均成功（44254867148），21 个附件齐全；本机安装已验签更新并核对「家宽代理」入口。网站最终镜像 02bb5b3 构建成功（44255240587），云端检查通过（44255252292），部署运行 44255723278。分发清单与 Hub 构建已准备，等待生产同步和完整分发校验。
最终验收：网站部署 [44255723278](https://github.com/nanashiwang/Xboard/actions/runs/44255723278) 成功，实际镜像修订为 02bb5b3545f217d09f571588f24c022165a645c7；公网 `/proxies` 返回 302 到 `/#/proxies`，账户健康接口正常，公开 panel.js 与本地验收文件逐字节一致（SHA256 0c88c2b0867d18c9ae77d2e13989a7c67c8939cb4921281963fd46512d07ba2d）。生产未使用真实用户登录做 UI 验收，布局证据来自本地浏览器。网站 [web-20261118-02bb5b3](https://github.com/nanashiwang/Xboard/releases/tag/web-20261118-02bb5b3) 已发布并核对 3 个附件。

客户端 [0.1.16](https://github.com/nanashiwang/Xboard/releases/tag/capybara-v0.1.16) 自动发布成功；官网下载同步 44256501991 成功，主站 current 与 Hub recovery 索引均为 0.1.16。分发清单提交 1349b0bfd8fe1509e23e1cd079b7716939e2d4eb；Cloudflare Pages 生产部署 572775c8-26ee-44f1-8c14-d1985693c2c3，控制台已确认成功。[完整分发验收 44256759872](https://github.com/nanashiwang/Xboard/actions/runs/44256759872) 成功：21 个 Release 附件、7 个完整 Hub 安装包、2 个恢复 JSON、两条路径的四平台更新签名与入口签名全部通过。上述等待项已完成；本轮不更改库存、价格和节点授权。最终发布记录随本次文档提交推送 master，提交号以 Git 历史为准。

<!-- proxy-sales-20261118:end -->
