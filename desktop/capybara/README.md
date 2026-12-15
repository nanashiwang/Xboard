# 卡皮巴拉桌面客户端

蓝色山水旅行水豚首页与地球头像图标，面向本站账号的 Windows、macOS、Linux 桌面客户端。源码版本 **0.1.29**，发行状态以根目录进展为准。未登录首页及登录弹窗提供“注册账号”，在官网注册后返回授权页，确认即可登录客户端；沿用官网验证码、邀请码及注册策略。代码位于 Xboard 仓库的独立 desktop/capybara 工程，PHP 镜像不包含桌面构建文件。

## 已实现

- 「我的代理」独立管理家宽固定端点，39 元/月、最高 100 Mbps、不限累计流量。实际购买、余额结算、续费、重置认证和 SOCKS5/HTTP 连接共用已有账号，代理权益不覆盖原 VPN 套餐。客户端从受限 API 重新取回本人有效配置，一次只建立一种连接；切换回 VPN 重新验证原订阅，代理到期停止内核并恢复系统代理。需要部署对应库存/销售 API 和节点授权代理；本版不提供代理 UDP 转发。[正式接入决定](../../.agents/notes/implemented/feature/2026-11-18-residential-proxy-sales.md)。

- 页面框架统一：首页、套餐、邀请、账户与帮助共用外框及侧栏尺寸；Logo、通知铃铛、导航和账户入口切页不跳动。首页节点内部滚动，其他页面只滚动内容区，切页回到顶部。

- 系统通知：侧栏铃铛同步官网公开公告，支持未读红点、详情、分页、刷新和本页已读；启动、打开、回到窗口及每五分钟刷新，公告内容更新后重新提示。已读保存在本机；同内容源不代表网页版已读状态互通，未新增 OS 推送。见[通知决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-notifications.md)。
- 邀请好友：查看和生成本人邀请码，复制固定官网注册链接与分享二维码，展示注册人数、佣金统计和分页明细；额度、一次性/长期有效、注册状态及比例读取服务器。生成需主动点击，提现和余额划转在官网办理；需要服务器部署配套 `client/invite/*`。见[邀请决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-invitations.md)。

- 山水首页：适配窗口高度，主界面固定，节点列表内部滚动；最小 760×620 保留连接、流量和测速操作。大连接按钮、当前节点、规则分流说明、真实流量和连接检测；右侧节点列表支持搜索、按节点名称识别地区筛选及多分流组切换。移除独立线路页，有效账号登录后自动加载本人套餐节点，无需先开启系统代理；点击节点即可连接或切换。系统代理成功开启后立即显示已连接，线路检测在后台进行；检测未通过时提示连接待检查；套餐状态较新时连接前跳过账号同步。断开后保留选择，再点击当前节点也可恢复连接。一键测速分别展示入口 TCP 和真实节点 HTTPS 结果，同一入口只检测一次，各最多六路并发。联网限时 12 秒，确认 204 后显示延迟，超过 5 秒标记「响应慢」。见[首页决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)、[节点决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)、[即时连接决定](../../.agents/notes/implemented/feature/2026-12-01-capybara-instant-connect.md)、[选择连接决定](../../.agents/notes/implemented/feature/2026-10-27-capybara-select-connect.md)与[测速与订阅决定](../../.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)。

- 套餐页：公开浏览套餐、登录后选择周期/优惠码并下单，沿用网站余额/折扣/换购计算；恢复待支付订单、选择支付方式、浏览器支付或客户端二维码、取消和完成后同步。账户资料从左下角进入。需要服务器部署 `client/plans` 与 `client/store/*`；支持零元开通，支付平台返回不代表开通成功。见[购买决定](../../.agents/notes/implemented/feature/2026-10-25-capybara-store.md)。

- 账号登录（浏览器授权）：复用 capybarago.uk 已登录账号，确认后返回客户端；未登录先走官网，支持右上角关闭或 Esc 取消、重新打开和五分钟过期；alpha.10 移除弹窗底部重复的“取消”按钮。客户端不收集网站密码，网页令牌不离开浏览器；桌面令牌只经原生一次性兑换，设备 UUID、系统凭据库、串行续期和退出登录保留。见[授权决定](../../.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)。
- macOS 正式版按设备在钥匙串保存会话，沿用同一 Developer ID 的新版本可静默续期。旧版第一次升级可点击「恢复登录」，授权读取旧条目；用户退出后不再查找历史记录。临时签名开发构建仍按二进制隔离。[登录迁移决定](../../.agents/notes/implemented/bug-fix/2026-11-23-capybara-upgrade-session.md)
- 钱包支持直接充值与最近十笔充值记录。服务端核对已支付金额和通道后将本金计入与网页共用的余额。[钱包充值决定](../../.agents/notes/implemented/feature/2026-11-23-wallet-topup.md)
- 每 30 秒直接请求 `user/subscription`，展示剩余流量、用量、重置时间和到期时间；耗尽、到期、无套餐与同步失败有不同提示。资格失效会停止连接，状态发生变化时尝试系统通知（是否显示受系统通知权限控制）。
- 首页“分流模式”可切换规则、全局、直连；“管理规则”支持域名、域名后缀、IPv4/IPv6 网段，处理方式可选真实节点/代理组、直连或拦截，可编辑、删除和排序。自定义规则从上往下优先于套餐规则，只在规则模式生效；规则与全局自动识别可解析为内网地址的域名并直连，全局的公网流量仍走所选节点。直连默认使用系统 DNS，保留订阅显式解析设置；仅企业 DNS 可解析的域名可能仍需显式直连规则。见[内网决定](../../.agents/notes/implemented/bug-fix/2026-10-27-capybara-private-network-routing.md)。规则与全局切换沿用当前已选的实际节点，经直连后切回也保留；多分流组只调整首页当前组，其他组保持。自动选择组仍由内核决定出口。设置由原生校验/确认并保存，重启与订阅刷新继续使用。模式影响新连接，点节点或连接按钮可开启系统代理，连接按钮可手动断开。见[分流决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-routing.md)。
- 首页“更新订阅”立即下载、校验并应用本人节点配置，显示独立的上次成功时间；帮助设置可选30分钟或1/3/6/12/24小时，默认1小时并保存在本机。原生后台按实际时间检查到期，休眠后补查；普通失败保留有效旧配置，登录或套餐失效仍停止连接。配置更新成功不代表线路连接可用，也不会更改服务器的外接公钥或地址。
- 一键系统代理、线路选择、连接检测。连接前重新核对套餐，登录后准备经 SHA256 校验的本人配置；未连接时点节点先核对套餐和最新节点，再启用代理；已连接切换只确认本地节点，不重复账号请求、代理启用或外网检测。按钮状态以原生返回为准，失败可重试；见[节点即连接决定](../../.agents/notes/implemented/feature/2026-10-27-capybara-select-connect.md)。
- Windows 系统代理使用兼容原生 HTTP 客户端的统一地址，修复 YuanHeng/Codex 等应用可能绕过代理直连超时的问题；兼容恢复旧版代理格式。0.1.9补齐本机地址绕过，避免Codex访问元衡127.0.0.1端口也进入全局代理；保留用户已有代理例外，断开时恢复原值。更新后断开再连接应用新设置，实际网络仍需在故障电脑复验。见[兼容修复](../../.agents/notes/implemented/bug-fix/2026-10-27-capybara-windows-proxy-compat.md)。
- 独立连接管理进程，在主程序退出、崩溃或内核退出时尝试恢复原代理；保留恢复记录供下次启动修复。检测到已有系统代理时拒绝覆盖，需先关闭其他代理客户端。
- 浅色、深色、窄窗口、登录弹窗、账户中心/支持入口与不含凭据的诊断摘要。
- 每 6 小时检查应用更新，重启保留周期、休眠恢复补查，帮助页可立即检查。用户确认后才下载；Windows/macOS/AppImage 验签、恢复系统代理后安装重启。DEB 确认后打开官网下载页，交由系统安装器更新。更新检查独立于套餐同步。

- 启动与后台：帮助与设置可开关“开机自启”，默认关闭；登录系统后后台启动，不自动连接代理。关闭窗口隐藏到后台，托盘提供打开与退出；明确退出、注销、资格失效和安装更新会停止内核、恢复系统代理。见[后台决定](../../.agents/notes/implemented/feature/2026-10-26-capybara-background-startup.md)。

0.1.12 将账号、浏览器授权、订阅、邀请和下载更新迁至 capybarago.uk，帮助页提供 capybarahub.fyi 官方导航。原账号、设备标识、套餐和更新公钥保留；旧域不可达的旧版需从导航下载后覆盖安装一次，macOS 沿用现有重新授权边界。尚未实现多入口自动选路或冷启动离线恢复。

## 首版边界

| 平台 | 构建目标 | 首版系统代理 |
| --- | --- | --- |
| Windows | x64，NSIS 安装包 | 当前用户 Internet Settings |
| macOS | Apple Silicon / Intel，DMG | networksetup；最低系统版本 12 |
| Linux | x64，DEB / AppImage | GNOME / gsettings，需要桌面会话和系统密钥环 |

- 首页当前线路下可选「系统代理」或「本机 TUN」。普通套餐的 TUN 通过虚拟网卡接管游戏、命令行等应用，仍按规则、全局或直连模式选路。UDP 需节点支持；已购家宽使用系统代理。断开后可更换接管方式。Mac 每次连接时授权临时网卡和 DNS。Windows 选中本机 TUN 且提示缺少权限时，点「以管理员身份重启」，确认系统授权，在新窗口重新连接。取消授权后仍可选系统代理。Linux 需可用的 /dev/net/tun 和内核网络权限。使用 DEB 时，管理员可用 `dpkg -L capybara` 确认安装包内的 mihomo 路径，再对该 root 管理的文件执行 `sudo setcap cap_net_admin,cap_net_raw+ep /实际安装路径/mihomo`，更新后重查。AppImage 挂载为只读，需配置 TUN 权限时使用 DEB。参见[接管决定](../../.agents/notes/implemented/feature/2026-12-01-capybara-local-tun.md)。
- Linux KDE 等其他桌面的自动代理适配、Windows/Linux ARM 安装包不在此次矩阵中。
- 服务端计费上报有延迟，30 秒轮询不代表字节级实时计费。节点更新与流量状态查询是两个独立周期。
- 站点 API 固定为 `https://capybarago.uk`，使用系统外的直连 HTTP 客户端并禁止重定向；其他软件或系统级 TUN 仍可能影响真实路由。
- 配置只接收本站下发的内置节点、代理组、规则和 DNS。不会继承订阅中的 TUN、对外监听、脚本、外部 UI 或本地证书路径；依赖外部 providers 的自定义模板需要单独适配。
- 未配置 Windows 代码签名或 macOS Developer ID 公证；更新签名只验证来源与更新包完整性。旧 alpha.1/alpha.2 需手动安装 alpha.3 或更新版本一次，之后才能接收后续更新。构建成功不代表三系统真实账号、代理权限、安装升级、休眠恢复和所有网络环境已验收。
- 服务端配套支持 `X-Core-Version`，应用版本不再误作 Mihomo 版本。alpha.6 浏览器授权需要服务端部署相应接口并迁移 `client_browser_logins`，生产终态见根目录进展记录；只安装新客户端不能补齐服务端能力。

## 开发与检查

需要 Node.js 22、Rust stable 和 Tauri 各平台的编译依赖；Linux 还需 WebKitGTK 4.1、DBus、libsecret、AppIndicator 和 librsvg 开发包。

```sh
cd desktop/capybara
npm ci
npm run core:prepare
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run desktop:dev
```

`core-assets.json` 固定 Mihomo v1.19.33 的官方资产及 SHA-256。`core:prepare` 校验压缩包后解压，不在用户首次连接时下载内核。可通过 `CAPYBARA_CORE_ARCHIVE` 提供预下载的同一官方压缩包，摘要不符即失败。内置 `geoip.metadb` 同样验证固定摘要，避免首次启动依赖远端规则下载。

开发预览支持 `?preview=notices-empty`、`notices-error` 检查通知空态和错误；`?preview=active` 展示模拟公告。邀请支持 `invite-guest`、`invite-empty`、`invite-error` 等场景，全部仅开发环境启用。

在开发服务器打开 `?preview=win-tun`，可预览 Windows 选中本机 TUN 且尚未提权的首页。浏览器内点击重启按钮只模拟授权成功。真实 UAC 弹窗需在 Windows 客户端验收。

开发界面：`npm run dev` 后访问 `http://127.0.0.1:1420/`。套餐预览支持 `?preview=store-guest`、`store-pending`、`store-qr`、`store-processing`、`store-empty`、`store-error`。只有开发服务器支持 `?preview=active`、`?preview=exhausted`、`?preview=offline`，明确标注模拟数据；生产构建关闭模拟桥接，普通浏览器不能登录或修改系统代理。

## 构建与发布

```sh
npm run desktop:build
```

[Capybara Desktop 工作流](../../.github/workflows/capybara-desktop.yml)在各平台运行前端测试、Rust 测试、真实打包内核的控制接口/配置回退测试，构建四个目标的五个安装包并产生摘要。手动触发且 `publish=true` 时，只有全部目标成功才创建 `capybara-v<version>` Release 及源码附件（带后缀版本为预发布）；正常 push 仅构建。版本需同步 package.json、Cargo.toml 和 tauri.conf.json，说明写入 RELEASE_NOTES.md。

本地检查、GitHub Actions、安装包发布和生产验证分别记录在[进展日志](../../progress-log.md)。架构约束见[决策笔记](../../.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)；图片说明见 [BRAND.md](BRAND.md)，许可证和来源见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

## 更新分发

开发预览另支持 `?preview=keychain` 查看授权受阻状态，不访问真实钥匙串。

开发预览另支持 `?preview=update` 与 `?preview=update-deb`，不会下载或安装文件。

正式发布使用仓库 Secrets `CAPYBARA_UPDATER_PRIVATE_KEY`、`APPLE_CERTIFICATE`（含私钥的 Developer ID Application P12 的 Base64）和 `APPLE_CERTIFICATE_PASSWORD`（导出密码）。Mac 发布任务在临时钥匙串导入身份，验证两个不同的签名程序可以静默交接测试凭据，再验证实际应用签名；PR 构建不读取密钥，不生成可分发的签名更新索引。发布前验证四目标的包体及可信注释签名，缺包或验签失败阻止发布。更新签名与 Windows 发行者签名/macOS 公证是两回事。

Release 同时提供 `capybara-current.json`（0.1.12 起读取，capybarago.uk 下载地址）与 `capybara-latest.json`（旧版兼容，保留 taige.us 下载地址），指向同一批四目标签名包。发布后将安装包及两个索引加入 `.docker/downloads/manifest.json`，所有索引必须最后列出；执行现有 `sync-downloads`，全部附件及索引验证通过后才分别原子替换索引，不能只上传新索引。客户端使用每次检查的新查询参数避免静态缓存拖延检查。

密钥只保存在受限本机目录和 GitHub Secrets；公钥随应用配置发布。需保留私钥备份才能继续给已安装用户更新。机制与边界见[更新决定](../../.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)。
