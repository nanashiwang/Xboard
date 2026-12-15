### 家宽出口登记与上架

[后台入口](../public/assets/residential-capacity.js)使用管理员 stat/residential 下的 register、command 和 accept 接口。[登记与验收](../app/Services/ResidentialEnrollment.php)管理一次性凭据、租约与撤权确认；[第一阶段](../.docker/proxy-endpoints/ingress.py)独立核验实际出口。桌面仅使用本人资产的固定路由编号。[决策](../.agents/notes/implemented/feature/2026-11-23-proxy-host-enrollment.md)

### 管理端节点线路分组

「节点管理」从原管理员 `server/manage/getNodes` 获取真实节点，以隐藏根节点的 `parent_id` 引用归组。入口行的「后端详情」提供原生编辑入口，搜索、机器筛选及排序可处理全部记录。[分组实现](../scripts/frontend/admin-node-lines.js) · [分发包接入](../scripts/frontend/patch-admin-node-lines.php) · [决定与边界](../.agents/notes/implemented/feature/2026-11-22-admin-node-line-groups.md)

[七云退役机器清理](../.docker/production/prune-retired-machines.py)分批处理 SID 4–11 和 SID 15、16，生产运维先备份，再按身份、上报、绑定和库存复核。

[香港线路退役](../.docker/production/retire-qiyun-hk.py)同步删除机器 3、节点 325/338 及其面板监控映射。[自建线路验收](../.docker/production/verify-metering-nodes.py)核对其余六个出口。

### 管理端家宽代理库存

侧栏「家宽订阅与容量」使用原[管理员统计服务](../app/Services/ResidentialCapacityService.php)，返回 `proxy_inventory` 的去重有效买家、各状态端口总计和逐 IP 库存。下单与展示共用[主机接单条件](../app/Models/ResidentialProxyHost.php)。三项销售开关关闭且无有效订阅和占位的独享套餐自动收起。[下架命令](../app/Console/Commands/RetireDedicatedPlan.php)校验商品身份、有效订阅和未完成订单。[看板决定](../.agents/notes/implemented/feature/2026-10-30-residential-capacity-dashboard.md)

### 家宽代理按买家分配 IP

官网和客户端新购使用[同一销售服务](../app/Services/ResidentialProxyService.php)。在商品锁内对在线可售空位按「本人在该 IP 的持有端口数、端点 ID」升序分配。已到期且仍归属本人的端口计入，续费按指定端点办理。[库存与支付规则](../.agents/notes/implemented/feature/2026-11-18-residential-proxy-sales.md)

### 家宽代理固定第一阶段（0.1.18）

[原生连接](../desktop/capybara/src-tauri/src/residential.rs)从本人资产取地址和凭据，[桥接器](../desktop/capybara/src-tauri/src/residential_bridge.rs)将 HTTP/SOCKS5 送至第一阶段 443 的固定路径。[入口映射](../.docker/proxy-endpoints/stage1.py)验证下一跳证书并转到原 PX 端口，普通套餐独立。首页与首次连接均校验固定出口及 Google 204。[决定与验证](../.agents/notes/implemented/architecture/2026-11-22-residential-stage1.md)

# Xboard 能力地图

Mac 正式包使用 [Developer ID 发布流程](../.github/workflows/capybara-desktop.yml) 和[按设备保存的钥匙串会话](../desktop/capybara/src-tauri/src/credentials.rs)。[钱包](../desktop/capybara/src/Wallet.tsx)使用设备绑定的 `client/store/topup` 创建充值单，复用 checkout 和网关验签，[到账服务](../app/Services/WalletTopUpService.php)核对收款通道、交易和金额，更新本人账户余额。

订阅校验由 [Account::config](../desktop/capybara/src-tauri/src/account.rs) 处理。200 校验下载正文，304 校验已应用配置；缺少 ETag 时复用鉴权的 `client/config?format=mihomo&delivery=url` 元数据。[订阅复核决定](../.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

桌面首页调用原生 `test_nodes`，对当前配置中的真实节点发起最多六路 HTTPS 检测，每节点单次限时 12 秒，回读回环内核的目标 204 记录；超过 5 秒的有效结果保留毫秒数并标慢，分别呈现截止超时、本次不可达与本地错误。共享 TCP 入口独立计时，限时 1.8 秒。`refresh_subscription` 在账号与套餐检查后发送已应用配置的 ETag，验证 304 或新正文，再决定是否重载。[测速与条件更新决定](../.agents/notes/implemented/feature/2026-11-22-capybara-probe-refresh.md)

[首页节点超时实测](../progress-log.md#desktop-node-timeouts-20261124)对照五条线路的 5 秒与 12 秒结果、两款客户端的实际 HTTPS 请求及同一时段的生产出口检查。

[第一阶段入口跨境丢包诊断](../progress-log.md#stage1-mobile-loss-20261130)对照本机内核测速、Wi-Fi 与隧道路径、入口主机状态及美国看板服务器视角。

[同节点客户端对照](../progress-log.md#same-node-sr-compare-20261201)比较 Shadowrocket、绑定 Wi-Fi 的同版内核及被其他隧道接管的卡皮巴拉。

首页「连接检测」使用当前内核的本地代理，请求 Google 的 HTTPS 204 检测地址；普通节点的检测结果保存在连接状态中。按钮复检和点选新节点各有独立处理。[原生命令](../desktop/capybara/src-tauri/src/main.rs) · [实机复检](../progress-log.md#desktop-check-1511-20261122)

[桌面测速与订阅更新实测](../progress-log.md#desktop-latency-subscription-20261122)记录首页操作耗时及 TCP 与完整代理请求的测量差异。

[FriendHosting 三节点测速排查](../progress-log.md#friendhosting-20261122)记录客户端、独立入口健康页、出口隧道和生产代理验收的分段实测。

<!-- upload-only-20261107:start -->
上传单向计费：[TrafficBilling](../app/Services/TrafficBilling.php)统一解释 upload_only/download_only/无标记双向快照；[UserService](../app/Services/UserService.php)新任务默认 upload_only，用户额度及日统计只计上传乘倍率，节点统计保留双向。[方向回归](../tests/Feature/Operations/DirectionalTrafficBillingTest.php)验证新入队、序列化、旧任务重试、三个计费模式与原始节点统计；[审计](../.docker/production/audit-traffic.php)按快照核对，不输出身份凭据。生产 1839948 已部署，七个运行源哈希及真实两笔任务对账通过：上行 60,279×2=120,558，下行 7,880 不扣。见[当前决定](../.agents/notes/implemented/feature/2026-11-07-upload-only-billing.md)。

八个节点的 UDP 方向修复继续沿用[固定构建](../.docker/dedicated/build-node.sh)、[原子安装器](../.docker/dedicated/install-metering.py)与[内部监控 TCP/UDP 探测](../.docker/production/verify-metering-nodes.py)；本轮未重启节点。部署后七条自有线路 HTTPS/UDP 通过，扩展 #392 仍失败。客户端模式没有上报，不能从服务端用量判断规则/全局；客户端 DIRECT 不进入节点计费。见[上线验证](../progress-log.md#2026-11-07计费改为只上传)。
<!-- upload-only-20261107:end -->


<!-- traffic-audit-20261107:start -->
流量扣量审计：[工作流](../.github/workflows/traffic-audit.yml)经既有生产 SSH 执行[只读脚本](../.docker/production/audit-traffic.php)，输入规范化邮箱 SHA256；SQLite query_only 与单一读取事务核对用户双向额度、按倍率日统计、重置、全站节点汇总、失败队列及运行哈希。输出字段白名单，无邮箱/UUID/凭据/原始错误；全站节点量不等于目标用户逐节点量。反推上报量不证明真实传输；统计任务通过用户整批事务与节点日报/累计事务防止失败后部分提交重复，见[故障注入回归](../tests/Feature/Operations/TrafficStatRetryTest.php)与[修复决定](../.agents/notes/implemented/bug-fix/2026-11-07-traffic-stat-retry-atomicity.md)。见[审计决定](../.agents/notes/implemented/process/2026-11-07-traffic-accounting-audit.md)。
生产修复 `b48053d` 的运行源哈希和 Healthy 已核验；近期用户任务读取默认保留 60 分钟，最多 10,000 条，输出五分钟汇总和节点计数，不输出 IP 或序列化任务。
<!-- traffic-audit-20261107:end -->


<!-- browser-session-20261107:start -->
网页登录保持：[用户包](../theme/Xboard/assets/umi.js) PN 与[管理构建补丁](../scripts/frontend/patch-admin-session.php)将新登录 localStorage 保留 30 天；管理 manifest 与 HTML 使用补丁内容哈希入口。[用户导航](../theme/Xboard/patches/session-navigation.js)临时故障保留令牌并取消导航，明确认证拒绝清除。[AuthService](../app/Services/AuthService.php)仍签发一年 token，退出/撤销规则不变。[测试](../tests/Frontend/browser-session.test.cjs)验证时间、删除、错误分类和发行补丁；[生产只读检查](../.docker/production/verify-web-session.php)核对运行文件与配置。旧会话重新登录生效，不跨域迁移；本地及 CI 通过，`20261107-7277048` 已上线、运行文件/配置/公开脚本哈希已验；真实账号重登与实际 30 天等待仍未验收。证据见[进展](../progress-log.md#2026-11-07网页登录保持时间)与[决定](../.agents/notes/implemented/bug-fix/2026-11-07-browser-login-retention.md)。
<!-- browser-session-20261107:end -->

<!-- dedicated-probe-recovery-20261105:start -->
独享出口恢复：NAS 1.1.0 [探针](../tools/node-probe/probe.py)的 panel_url 已从不可达旧域改为 capybarago.uk，令牌/镜像/state/七节点范围保持；单文件绑定原子替换后仅重建探针容器。[原健康服务](../app/Services/DedicatedExitHealthService.php)依据新鲜真实样本恢复 #14，五名额及购买列表已验，不手改健康或容量。见[恢复决定](../.agents/notes/implemented/bug-fix/2026-11-05-dedicated-probe-panel-origin.md)、[运维](./zh-CN/installation/node-probes.md)与[验收](../progress-log.md#2026-11-05恢复独享出口与-nas-探针面板连接)；真实客户新购与长期稳定未验，荷兰独立探测异常不纳入。
<!-- dedicated-probe-recovery-20261105:end -->

<!-- hub-recovery-20261103:start -->
客户端Go/Hub恢复：[入口目录](../desktop/capybara/src-tauri/src/entries.rs)验证签名清单和无凭据探针，[账号](../desktop/capybara/src-tauri/src/account.rs)受控GET切换、写操作不重放，[更新器](../desktop/capybara/src-tauri/src/updates.rs)双索引及包失败备用；[Hub](../.docker/hub/build.py)静态恢复元数据与固定GitHub包代理，[备用域名运维](../.docker/production/configure-hub-domain.py)严格TLS直回同账号源站。[订阅地址](../app/Utils/Helper.php)仅在固定备用Host生成备用URL，支持用户手动重新导入。0.1.14已发布部署，[只读分发验收](../.github/workflows/verify-capybara-distribution.yml)已核对21个Release附件、Hub的7个完整包和2个恢复JSON及两路签名；第三方自动切换、离线许可及双后端不在本轮。见[决定](../.agents/notes/implemented/architecture/2026-11-03-client-hub-recovery.md)与[进展](../progress-log.md#2026-11-03客户端-gohub-自动兜底)。
<!-- hub-recovery-20261103:end -->

<!-- subscription-network-20261103:start -->
第三方订阅网络诊断：[短订阅路由](../routes/web.php)、[控制器](../app/Http/Controllers/V1/Client/ClientController.php)、[ClashMeta 响应](../app/Protocols/ClashMeta.php)沿用 client 鉴权及 subscription-userinfo 头；手机 TLS 超时发生于 HTTP 响应前。2026-11-03 无代理 Windows 新域公开接口 6/6 成功、旧域错误解析/固定正确 IP 后 TLS 重置；真实客户端域名及手机网络尚未知，未验证真实订阅或宣称修复。见[证据与边界](../progress-log.md#2026-11-03订阅导入与流量同步网络诊断)。
<!-- subscription-network-20261103:end -->

<!-- taige-simple-home-20261103:start -->
taige简洁首页：[入口服务](../app/Services/WebsiteEntryService.php)按`account_entry_hosts`仅匹配taige.us；[模板](../resources/views/home/entry.blade.php)显示登录/注册两入口，复用内容哈希CSS及主包预加载。Go、board、API/授权/下载边界保留。PHP24/235、前端13通过，生产84e52a0 Healthy，浏览器首页/登录/注册往返已验；见[决定](../.agents/notes/implemented/feature/2026-10-23-capybara-website-home.md)。
<!-- taige-simple-home-20261103:end -->

<!-- capybara-invitation-20261103:start -->
邀请导航：[桌面链接](../desktop/capybara/src/invite-model.ts)与官网主题统一Hub `?invite=CODE`；[静态脚本](../.docker/hub/invitation.js)仅允许8位字母数字邀请码及固定Go/taige目标，下载返回保留，不透传订阅凭据。旧taige兼容更新源和包经代理可读；旧客户端no_proxy限制仍存在。0.1.13四目标19附件已发布，生产7bca7ce Healthy，Hub已上线；真实注册页邀请码填入、官网线上版本化脚本一致、Mac应用内升级均通过。官网/原生登录会话已失效，实际登录后复制按钮未复验；组件复制/二维码回归已过。见[决定](../.agents/notes/implemented/feature/2026-10-26-capybara-invitations.md)。
<!-- capybara-invitation-20261103:end -->

<!-- capybara-migration-20261103:start -->
### 客户端入口同步迁移（0.1.12）

[Account](../desktop/capybara/src-tauri/src/account.rs)固定Go同源承载登录、订阅、套餐和刷新；[更新器](../desktop/capybara/src-tauri/src/updates.rs)读取Go新版索引、限制精确版本化包路径；[发布脚本](../desktop/capybara/scripts/update-manifest.mjs)生成旧版兼容及新版索引；[分发同步](../.docker/downloads/sync.py)先验证附件及全部索引再发布。安装身份/公钥不变，帮助页打开Hub；旧域已断需覆盖升级，多源选路与离线恢复待实施。本地75前端/17脚本/60 Rust及7分发测试通过，四目标与19附件已公开；Windows安装版本/配置保留已验。官网15项151断言、教程4项、Hub静态构建通过；生产分发、官网目录、Hub及教程已上线；Mac0.1.5覆盖升级后完成Go授权、套餐/节点同步、手动订阅刷新及更新检查。Windows无代理完整Go包下载与摘要通过；不把配置同步当节点转发验收。见[决定](../.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)。
<!-- capybara-migration-20261103:end -->

<!-- registration-abuse-20261103:start -->
注册防滥用：[RegistrationGuard](../app/Services/Auth/RegistrationGuard.php) + 路由中间件限定注册/发码/恢复，Redis原子多维额度、验证码单次消费，已有用户恢复保留；[配置API规则](../app/Http/Requests/Admin/ConfigSave.php)、[策略快照命令](../app/Console/Commands/RegistrationSecurity.php)、[Turnstile维护源](../theme/Xboard/patches/turnstile-component.js)、[代理修正](../.docker/production/registration-proxy.py)与[线上身份验证](../.docker/production/registration-proxy-verify.py)。[操作边界](../scripts/security/README.md)及[进展](../progress-log.md#2026-11-03注册防护实施)已上线并区分本地、CI、生产和真人验收；原63账号不自动处置，发信/订单/流量继续独立复核。
<!-- registration-abuse-20261103:end -->

<!-- capybara-panel-update-20261103:start -->
登录加载：[WebsiteAssetService](../app/Services/WebsiteAssetService.php)固定三文件白名单、SHA256路径、immutable/ETag/304及错误版本404；[模板](../theme/Xboard/dashboard.blade.php)提前modulepreload并内联启动器，[加载反馈](../public/assets/capybara-home/panel-loading.js)观察控件、10秒提示、失败/重试，保留历史模式刷新及pageshow错误状态。HTML/API/订阅不公共缓存。客户通知：[固定活动](../.docker/mail/hub-address-notice.php)、[工作流](../.github/workflows/hub-address-notice.yml)、[模板](../resources/views/mail/default/hubAddressUpdate20261103.blade.php)，每批25封、持久去重及生产revision校验、仅聚合输出。生产d7b4659 Healthy、无代理完整主包及304通过；已发送快照127封，SMTP接受127/最终失败0/待发送0，1次历史454限流已恢复；收件箱结果未验证。详情见[进展](../progress-log.md#2026-11-03登录加载优化与地址通知)。
<!-- capybara-panel-update-20261103:end -->

<!-- capybara-login-latency-20261103:start -->
登录启动性能：[home.js](../public/assets/capybara-home/home.js)跨home/panel边界整页刷新，再动态加载umi.js；[模板](../theme/Xboard/dashboard.blade.php)只有引导脚本defer，未提前加载主脚本，[入口样式](../public/assets/capybara-home/entry.css)在panel模式隐藏按钮。主JS约1.42MB/压缩434KB且未明确设置资源缓存头，等待期间无进度UI；公开配置请求不是根应用挂载的前置await。本段为实施前诊断，后续优化见上方当前能力；现有hash历史行为继续保留；[诊断证据](../progress-log.md#2026-11-03点击进入官网后登录页显示延迟)。
<!-- capybara-login-latency-20261103:end -->

<!-- capybara-go-relay-20261103:start -->
Go 网络入口：仅 DNS A155.103.118.155 → 严格 HTTPS107.173.191.23；[跳板配置](../.docker/production/go-relay.conf)、[受控安装/回退](../.docker/production/go-relay-deploy.py)、[源站独立信任工作流](../.github/workflows/go-relay-origin.yml)。共享站点不变，身份头覆盖、源站信任、webroot续期模拟和ACME fallback已验；最终Windows普通解析首页/API/完整JS通过且哈希匹配，但前序独立连接仍超时，稳定性未完成验收。Hub Pages及旧客户端0.1.9边界保留。见[实施决定](../.agents/notes/implemented/architecture/2026-11-02-go-direct-relay.md)及[证据](../progress-log.md#2026-11-03go-应用关闭橙云并切至跳板)。
<!-- capybara-go-relay-20261103:end -->

<!-- capybara-direct-check-20261102:start -->
新域单点直连验收：Windows 无代理环境下 Hub/Go 首页、Go 公开 API、安装包 Range 有成功样本；顺序访问仍间歇超时、登录主脚本 20 秒失败，完整无代理用户流程尚未通过，不能标记为稳定恢复。见[实测证据](../progress-log.md#2026-11-02新双域-windows-无代理验收)；无配置/客户端变更。
<!-- capybara-direct-check-20261102:end -->

<!-- capybara-cloud-entry-20261102:start -->
双域网页已上线：[Go 域名准入](../app/Services/WebsiteEntryService.php)、[白底按钮视图](../resources/views/home/entry.blade.php)、[独立 Hub 构建](../.docker/hub/build.py)、[Pages 发布源](../.docker/hub/README.md)、[域名运维](../.github/workflows/configure-go-domain.yml)。仅 Go 根页使用按钮；API/订阅/授权/下载、hash 面板与旧域继续原业务。主链接 app_url/subscribe_url 已切 Go，显式白名单保留旧域且拒绝未知域；promote/rollback-settings 只修改两项公开地址。生产 revision 0a068f7 与公开流程验收见[进展](../progress-log.md#2026-11-02双域云端上线)；客户端多入口恢复仍待实施。
<!-- capybara-cloud-entry-20261102:end -->

<!-- client-resilience-plan-20261102:start -->
客户端恢复待实施：[多入口/离线续用提案](../.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md)核对现有固定账号与更新域名、连接前在线门禁、会话轮换和冷启动缓存缺口；规划覆盖升级、可信入口选择、独立分发与有界离线许可。此为 proposed，不代表当前客户端已有自动切线或离线恢复；[进展与实施顺序](../progress-log.md#2026-11-02客户端恢复与多入口规划)。
长期稳定目标细化：两条独立服务入口、两处独立恢复分发、有效缓存冷启动、双节点入口，后续双应用/单写主备数据容灾；三网分组验收与故障演练，仍为 proposed。见[目标与交付门槛](../.agents/notes/proposed/architecture/2026-11-02-client-entry-resilience.md#长期稳定方案与交付门槛)。
用户选定 Hub/Go 分工：[导航与单按钮入口预览](./previews/capybara-entry/README.md)、[双域方案](../.agents/notes/implemented/architecture/2026-11-02-hub-application-domain-split.md)。设计预览保留；正式 Hub/Go 已上线，导航页仅保留应用与下载入口，已移除账号提示、帮助区及页脚；Hub 不承担登录/API，Go 机器接口不经过按钮；客户端未修改。
<!-- client-resilience-plan-20261102:end -->

<!-- taige-access-20261102:start -->
网站访问现状（2026-11-02）：Windows 无代理直连确认 `taige.us` 错误解析，固定正确 IP 后 TLS 仍重置；TCP 可达及不同 SNI 告警对照高度符合域名干扰。`board.taige.us` 既有 CF 路径的首页、公开配置、下载页与完整 JS 请求成功，但另一 IPv6 地址及默认连接存在超时，不保证稳定或业务全流程。见[诊断与后续边界](../progress-log.md#2026-11-02taigeus-国内无代理访问诊断)和[入口决定](../.agents/notes/implemented/architecture/2026-10-22-website-flawless-relay.md)；下表 10 月历史成功记录不代表当前主域国内可达。
<!-- taige-access-20261102:end -->

<!-- singbox-template-20261030:start -->
sing-box 订阅兼容（2026-10-30）：`/api/v1/client/subscribe` 沿用用户订阅鉴权及可用节点筛选，经 [ClientController](../app/Http/Controllers/V1/Client/ClientController.php)、[SingBox](../app/Protocols/SingBox.php) 从 [SubscribeTemplate](../app/Models/SubscribeTemplate.php) 数据库读取模板；[默认 JSON](../resources/rules/default.sing-box.json)仅在首次迁移导入。默认基准为现代 DNS/路由动作，按内核版本降级；[专项回归](../tests/Feature/Desktop/SingBoxTemplateTest.php)覆盖完整合成香港入口导出与五版本内核 check。[决定](../.agents/notes/implemented/bug-fix/2026-10-30-singbox-template-compat.md)明确自定义模板不自动迁移；代码已随家宽看板部署，生产数据库模板未替换，配置检查不代表真实链路或计费验收。
<!-- singbox-template-20261030:end -->

<!-- residential-capacity-20261030:start -->
家宽订阅容量：[统计服务](../app/Services/ResidentialCapacityService.php)、[管理接口](../app/Http/Controllers/V2/Admin/ResidentialCapacityController.php)、[侧栏模块](../public/assets/residential-capacity.js)；管理员GET `stat/getResidentialCapacity`，有效订阅、独享分配/预留/每IP容量与共享授权分列，无身份凭据输出或分配副作用。共享按当前普通套餐权限识别，不因历史独享池记录漏报；仅监控来源排除。健康/套餐上限/备用/停售沿用现行规则。b138598已生产部署，线上聚合/未登录拒绝/HTTP资产验收通过；[决定](../.agents/notes/implemented/feature/2026-10-30-residential-capacity-dashboard.md)、[回归](../tests/Feature/Dedicated/ResidentialCapacityTest.php)、[上线状态](../progress-log.md#2026-10-30家宽订阅与出口容量看板)。
下载目录复用[ClientDownloadService](../app/Services/ClientDownloadService.php)，版本从受控分发清单的更新索引读取，历史包不混入当前安装器列表；[下载决定](../.agents/notes/implemented/feature/2026-10-23-capybara-client-downloads.md)。
后续展示调整：左侧“家宽订阅与容量”进入`#/?page=residential-capacity`独立页面，首页不再挂载或请求家宽统计；侧栏高亮、刷新/历史、手机菜单关闭及退出清理复用现有后台扩展边界。[页面决定](../.agents/notes/implemented/simplification/2026-10-30-residential-capacity-page.md)与前述统计规则分开维护，部署状态见进展。
<!-- residential-capacity-20261030:end -->

<!-- upstream-disappearance-20261028:start -->
外接线路当前状态（2026-10-28）：41条中31条被保护器撤下，四档可见外接0/0/2/10；剩余10条公开路径双目标也均失败。本次只读诊断与候选观察，未恢复或接纳新身份；守护的运行时证书覆盖仅28条AnyTLS，其余协议仍显示不等于健康。见[证据/后续恢复边界](../progress-log.md#2026-10-28外接节点消失与全量不可用复核)；下表历史接入/恢复数量不代表现态。
<!-- upstream-disappearance-20261028:end -->

<!-- us-retirement-20261028:start -->
美国出口当前映射：[操作脚本](../.docker/dedicated/rotate-us.py)、[受限事务](../.docker/dedicated/rotate-us.php)、[决定](../.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)。普通源324/323、固定源322与池14；最终五档实际订阅、37项代理/拒绝、9项QA撤权及原有权益对照通过，详见[进展](../progress-log.md#2026-10-28美国出口退租与替换)。
<!-- us-retirement-20261028:end -->

核对日期：2026-10-17；业务代码基线：`61919aa`。此表是检索入口，变更前仍需读当前实现；代码存在、测试存在与生产可用是不同结论。基础能力核对不包含线上账号、支付或管理后台浏览器验收；下方香港入口条目另记录本次节点生产验证范围。

路由总入口为 [RouteServiceProvider](../app/Providers/RouteServiceProvider.php)，分别加载 `/api/v1` 和 `/api/v2`；后台使用动态安全路径及 `admin`、`log` 中间件，用户接口使用 `user` 中间件，实际权限须沿路由逐层检查。

| 能力 | 页面或入口 | 权限、实现与数据来源 | 边界与相关验证 |
| --- | --- | --- | --- |
| 桌面办公网自动直连 | [内核配置](../desktop/capybara/src-tauri/src/engine.rs)、[模式说明](../desktop/capybara/src/routing-model.ts) | 规则/全局解析域名识别内网，公网全局走GLOBAL；直连缺省system DNS，保留订阅显式设置；不改系统DNS | 0.1.11本地前端75/脚本16/Rust59及构建通过；[决定](../.agents/notes/implemented/bug-fix/2026-10-27-capybara-private-network-routing.md)、[进展](../progress-log.md#2026-10-27办公网域名自动直连)；四目标及18附件/四目标签名已验，官网更新源未同步；Windows公司网络待复测，纯企业DNS域名可能需显式规则 |
| 桌面切换模式保留节点 | [原生模式事务](../desktop/capybara/src-tauri/src/nodes.rs)、[内核选择](../desktop/capybara/src-tauri/src/engine.rs)、[首页组提示](../desktop/capybara/src/Home.tsx) | 规则与GLOBAL沿用实际节点，经过直连保留；仅当前规则组，配置首刻生效/回读确认，失败恢复完整快照 | 0.1.10本地前端75/脚本16/Rust57及构建通过；[决定](../.agents/notes/implemented/bug-fix/2026-10-27-capybara-mode-selection.md)、[进展](../progress-log.md#2026-10-27切换分流模式保留节点)；自动组保留策略，不兼容目标报错；四目标构建/18附件/四目标签名已验，官网更新源未同步 |
| 桌面点击节点即连接 | [首页](../desktop/capybara/src/Home.tsx)、[组合命令](../desktop/capybara/src-tauri/src/main.rs)、[App回归](../desktop/capybara/tests/node-connection.test.tsx) | 主动点节点调用select_and_connect；未连接先资格复核（最近一分钟同步且仍在有效期内的 active 状态可跳过），再确认目标并选择，最后开启系统代理即显示已连接；外网检测后台进行，轮询只带回当前连接和线路的结果；已连接只切换，不检测不同步 | [连接与后台检测决定](../.agents/notes/implemented/feature/2026-12-01-capybara-instant-connect.md)、[选择连接决定](../.agents/notes/implemented/feature/2026-10-27-capybara-select-connect.md) |
| 桌面邀请好友与首页高度适配 | [邀请页面](../desktop/capybara/src/Invites.tsx)、[首页样式](../desktop/capybara/src/home.css)、[Desktop 邀请接口](../app/Http/Controllers/V1/Desktop/InviteController.php) | client.auth / client.device、本人数据、无套餐可用；复用官网统计和 [InviteService](../app/Services/InviteService.php) 额度；固定官网注册分享链接、原生令牌不入 WebView；首页固定视口、节点独立滚动 | [邀请决定](../.agents/notes/implemented/feature/2026-10-26-capybara-invitations.md)、[首页决定](../.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)；Desktop 68/617、前端50/脚本16/Rust23通过；最小窗口、滚动、明暗及异常预览已验，0.1.2 四目标发布/官网同步及原生本人邀请码、二维码、复制已验，生产 a0915f8 Healthy；原生滚轮工具限制见进展，资金操作仍在官网 |
| 卡皮巴拉公开官网首页 | [内置主题入口](../theme/Xboard/dashboard.blade.php)、[首页视图](../resources/views/home/capybara.blade.php) | 公开服务端页面、本地 WebP；顶部不展示语言标识（6eb3c2f 已上线并完成桌面/手机复验）；无 #/ 时不加载面板，登录/套餐/注册沿用旧 hash 路由，下载复用 /clients；safe_mode 原入口校验保留 | [首页决定](../.agents/notes/implemented/feature/2026-10-23-capybara-website-home.md)、[回归](../tests/Feature/Desktop/WebsiteHomeTest.php)；15 项首页/下载测试通过，浏览器 320–1536px、历史往返、邀请码、菜单、FAQ 与失败状态通过；慢加载模式竞态已修复，新增 5 项 Node 回归；16272a2 已部署 Healthy，正式站登录/注册往返、手机布局及延迟启动浏览器复验通过，网络间歇超时见进展记录；不将装饰路牌当作实时节点库存 |
| 用户首页与管理后台 | [Web 路由](../routes/web.php)、[后台视图](../resources/views/admin.blade.php) | 首页由 [ThemeService](../app/Services/ThemeService.php) 加载；[管理路由](../app/Http/Routes/V2/AdminRoute.php)由 [Admin](../app/Http/Middleware/Admin.php)校验管理员身份 | 管理前端为 `public/assets/admin` 子模块，本地未展开；不能据后端代码声称页面已验收。涉及 UI 时须在真实项目壳中检查 |
| 网站 Flawless 入口与橙云试验 | [运维说明](./zh-CN/installation/website-relay.md)、[限定工作流](../.github/workflows/website-relay-origin.yml) | 11-02 主域开启 CF 代理，回源保留 155.103.118.155；board 原 CF 路径不变；只改代理开关，可单独关闭回退 | 控制台刷新与权威双栈解析已验，当前代理路径首页/公开配置/更新索引 200；无代理 Windows 主域仍 TLS 重置，未证明客户端恢复；新增 CF→跳板真实 IP 与续期未复验，见[试验记录](../progress-log.md#2026-11-02主域橙云代理试验) |
| 网站访问路径与速度诊断 | taige.us / board.taige.us、同源主 JS、公开 guest/comm/config | 公开 DNS、CF-Ray / 缓存 / 压缩响应头、分段耗时与浏览器登录页；[首页模板](../theme/Xboard/dashboard.blade.php) | [2026-10-22 核对](../progress-log.md#2026-10-22网站-cloudflare-路径与访问耗时核对)确认网站经过 CF；大陆无代理 IPv4 12 次中两次超时，IPv6 小样本成功；CF 缓存及 gzip 生效，源站直连主 JS 未压缩；源站回环与全运营商体验未验证 |
| 套餐、订单、折抵与余额 | [用户路由](../app/Http/Routes/V1/UserRoute.php)的 `plan/fetch`、`order/*`；管理路由的 `plan/*`、`order/*` | `user` / `admin`；[OrderService](../app/Services/OrderService.php)、[PlanService](../app/Services/PlanService.php)，[Order](../app/Models/Order.php)、[Plan](../app/Models/Plan.php)、[User](../app/Models/User.php) | 复用现有价格、折抵与开通流程；回归入口：[OrderCreditMigrationTest](../tests/Feature/Payments/OrderCreditMigrationTest.php)、[DedicatedExitTest](../tests/Feature/Dedicated/DedicatedExitTest.php) |
| Stripe Checkout 与回调 | 用户 `order/checkout`、[访客支付回调路由](../app/Http/Routes/V1/GuestRoute.php)、后台 `payment/*` | [PaymentService](../app/Services/PaymentService.php)、[Stripe 插件](../plugins/Stripe/Plugin.php)、[UsdPricing](../plugins/Stripe/UsdPricing.php)；`v2_order`、`v2_stripe_quotes` | 内部按人民币最小单位记账，美元报价持久化；回调校验签名、金额、币种、订单和项目归属；[StripeCheckoutTest](../tests/Feature/Payments/StripeCheckoutTest.php)。测试通过不等于真实结算 |
| 订阅与多客户端协议 | Web `/{subscribe_path}/{token}`、[ClientRoute](../app/Http/Routes/V1/ClientRoute.php)的 `client/subscribe` | `client` 中间件；[ClientController](../app/Http/Controllers/V1/Client/ClientController.php)、[ServerService](../app/Services/ServerService.php)、[协议输出目录](../app/Protocols)；用户、节点与分组数据 | 保留节点过滤、专属出口隔离和名称唯一性；节点用户下发另校验剩余额度、到期及封禁，订阅有节点或延迟正常不代表可转发；见[额度耗尽诊断](../progress-log.md#2026-10-19本机订阅流量耗尽诊断)；[SubscriptionNamesTest](../tests/Feature/Desktop/SubscriptionNamesTest.php)。[ClashMetaTemplateTest](../tests/Feature/Desktop/ClashMetaTemplateTest.php) 验证 Meta 专用模板、Google 规则和代理 DNS；见[修复笔记](../.agents/notes/implemented/bug-fix/2026-10-18-clashmeta-google-dns.md)。数据库自定义模板需显式更新，手机业务恢复另验 |
| 订阅到期与流量邮件提醒 | 系统邮件设置、用户提醒偏好、每日 `send:remindMail --force` 与每 5 分钟 `send:traffic-exhausted` | [Console Kernel](../app/Console/Kernel.php)、[MailService](../app/Services/MailService.php)、[耗尽提醒服务](../app/Services/TrafficExhaustedReminderService.php)、[耗尽邮件任务](../app/Jobs/SendTrafficExhaustedEmailJob.php)；SMTP、用户用量/重置周期、数据库成功记录、`send_email` 队列和邮件日志 | 耗尽按周期一次，失败可重试，独立模板；原 80% 预警保持每日窗口。[邮件回归](../tests/Feature/Mail/TrafficExhaustedReminderTest.php)、[决策](../.agents/notes/implemented/bug-fix/2026-10-19-traffic-exhausted-reminder.md)。本地与 CI 通过，生产已部署 c00e753；调度正常，验收时无耗尽用户，未触发实际投递 |
| 网页人机验证与边缘挑战排查 | 公开 `guest/comm/config`、邮箱验证码发送入口；Cloudflare 挑战在边缘执行 | [公开配置](../app/Http/Controllers/V1/Guest/CommController.php)、[邮件验证码控制器](../app/Http/Controllers/V1/Passport/CommController.php)、[CaptchaService](../app/Services/CaptchaService.php)；Turnstile siteverify、站点配置；边缘事件需 Cloudflare 账户权限 | siteverify 失败目前返回通用错误，源站无匹配日志不能证明验证成功；需区分整页挑战与表单组件，结合用户 Ray ID / 错误码定位。见[2026-10-21 排查](../progress-log.md#2026-10-21cloudflare-人机验证循环排查)；后续按用户确认[关闭站内 Turnstile](../progress-log.md#2026-10-21按确认关闭站内-turnstile)，公开配置与生产校验均确认关闭，边缘防护保持现状 |
| Clash 系统代理与 TUN 边界 | [客户端下载引导](../app/Services/ClientDownloadService.php)、[默认 Meta 模板](../resources/rules/default.clashmeta.yaml) | 订阅提供节点、规则和 DNS；系统流量接管、TUN 服务及权限由客户端管理；实际模板可来自数据库 | [2026-10-22 反馈核对](../progress-log.md#2026-10-22clash-tun-灰色与系统代理反馈核对)：默认 Clash/Meta 模板无 tun，未发现置灰客户端开关的逻辑；具体客户端、生产自定义模板与用户实测待补充 |
| 山水首页与节点选择 | [首页](../desktop/capybara/src/Home.tsx)、[样式](../desktop/capybara/src/home.css) | alpha.11 移除独立线路页，右侧搜索/地区筛选/多分流组复用真实 routes 和 select_route；连接、资格、同步、检测沿用原契约，无虚构测速数值；连接按钮保持左侧，低高度区域紧凑适配，避免遮挡卡皮巴拉 | [首页决定](../.agents/notes/implemented/feature/2026-10-26-capybara-scenic-home.md)；前端 29、网页/发布 12、Rust 15 项通过；明暗/760px/模拟切换/耗尽检查通过；alpha.11 四目标 Release 与 18 附件已核验，本机 alpha.11 安装/签名/原生首页检查通过；后续按钮左置已通过 760×620 至 1600×1000、错误横幅、未登录和节点独立滚动验收，前端 57/脚本 16 与构建通过；0.1.4 四目标与 18 附件完成，本机未登录/已登录首页按钮左置通过，官网更新源仍 0.1.2，见进展 |
| 卡皮巴拉自有桌面客户端 | [桌面工程](../desktop/capybara/README.md)、[App 首页](../desktop/capybara/src/App.tsx)、[原生账号模块](../desktop/capybara/src-tauri/src/account.rs) | 蓝围巾旅行水豚首页与地球头像图标；五页共用外框和侧栏尺寸，切页 Logo/通知/导航位置一致，主题开关位于侧栏；首页节点独立滚动、其他页内容区滚动；复用 Desktop API；凭据库续期、每 30 秒同步本人套餐，最近成功后 90 秒内的暂时网络错误静默重试；主备健康检查限时 6 秒，已验证入口可复用 120 秒、每小时配置更新、Mihomo 控制鉴权；系统代理由独立进程恢复 | [架构笔记](../.agents/notes/implemented/architecture/2026-10-23-capybara-desktop.md)；0.1.5 统一框架：前端 57 / 脚本 16、构建、五窗口五页坐标与本机页面切换通过，四目标及 18 附件完成，见[进展](../progress-log.md#2026-10-26卡皮巴拉统一页面框架)。早期前端 6 / Rust 5 / 后端 Desktop 37 测试通过，本地 Mac 包与窗口启动通过；三平台发布见进展。Alpha 不含 TUN；Linux GNOME，真实账号与系统代理另验。alpha.3 [更新模块](../desktop/capybara/src-tauri/src/updates.rs)每 6 小时检查、持久化周期、用户确认后验签安装，DEB 手动安装；[更新决定](../.agents/notes/implemented/feature/2026-10-24-capybara-updates.md)，前端 11 / Rust 8 / 发布校验 2 项通过；alpha.3 四目标 CI 与 Release 成功，18 附件全量摘要和 4 目标更新签名已验证，官网索引与 12 个新版文件完整下载校验、四目标签名、两域五包 Range 均通过；页面 8ecbd73 已部署 Healthy，文章 5 已同步 |
| 桌面自启与后台运行 | [启动设置](../desktop/capybara/src/DesktopSettings.tsx)、[原生生命周期](../desktop/capybara/src-tauri/src/desktop.rs) | 自启默认关闭，系统登录后后台启动；关闭隐藏，托盘与 Dock/单实例重开；明确退出恢复代理，更新保护保留 | [决定](../.agents/notes/implemented/feature/2026-10-26-capybara-background-startup.md)；隔离前端 35/脚本 12/Rust 17、本机自启启停与实际启动、关闭保留进程、明确退出通过；合并版关闭保留三进程、退出清理、重开恢复及 0.1.1 四目标发布/官网同步通过；边界见[进展](../progress-log.md#2026-10-26卡皮巴拉开机自启与后台运行) |
| 桌面节点自动加载与测速 | [首页](../desktop/capybara/src/Home.tsx)、[节点状态](../desktop/capybara/src/nodes.ts)、[原生节点服务](../desktop/capybara/src-tauri/src/nodes.rs) | 本人有效套餐配置 + 回环 Mihomo；首页强制更新订阅、独立成功时间、默认1小时并可设置周期；登录准备、独立节点锁、内核确认选择、六路并发、单次12秒HTTPS检测，超过5秒标慢；不自动开启系统代理 | [节点决定](../.agents/notes/implemented/feature/2026-10-26-capybara-ready-nodes.md)；0.1.6订阅更新与持久化周期、错误保旧/认证失效关闭已通过四目标发布及18附件核验，官网更新源0.1.6与公开下载已核验，见[进展](../progress-log.md#2026-10-27卡皮巴拉订阅手动更新与自动周期)；前端 38/脚本 12/Rust 19 与真实账号自动节点、测速/切换/重开恢复通过；现有代理未变。0.1.1 四目标 Release、18 附件通过；官网 12 文件/下载页/更新源/文章 5 已同步，生产 8d39e2c Healthy，见进展 |
| 桌面本机 TUN 接管 | [首页连接区](../desktop/capybara/src/Home.tsx)、[内核](../desktop/capybara/src-tauri/src/engine.rs)、[Windows 提权](../desktop/capybara/src-tauri/src/tun.rs)、[Mac 网络授权](../desktop/capybara/src-tauri/src/tun-macos.rb) | 普通套餐可选系统代理或本机 TUN。节点、规则和账户沿用现有入口。Mac 创建临时 utun，Linux 使用 /dev/net/tun，家宽使用系统代理。0.1.29 源码修复 Windows 冷启动竞态，等待 Wintun 就绪后才连接，未提权时首页可一键以管理员身份重启。 | [接管决定](../.agents/notes/implemented/feature/2026-12-01-capybara-local-tun.md) · [0.1.28 功能与分发验收](../progress-log.md#local-tun-20261201) · [Windows 启动决定](../.agents/notes/implemented/bug-fix/2026-12-15-capybara-windows-tun-startup.md) · [0.1.29 验证进展](../progress-log.md#win-tun-fix-20261215) |
| 桌面分流模式与本地规则 | [首页](../desktop/capybara/src/Home.tsx)、[规则管理](../desktop/capybara/src/Routing.tsx)、[原生分流](../desktop/capybara/src-tauri/src/routing.rs) | 首页提供规则、全局、直连按钮和自定义规则入口；结构化域名/后缀/IPv4/IPv6 网段，真实代理目标、直连与拦截；全局选择 GLOBAL，规则优先于订阅并按顺序匹配；原生持久化和热更新 | [分流决定](../.agents/notes/implemented/feature/2026-10-26-capybara-routing.md)；本地前端 57/脚本 16/Rust 34 与构建通过；0.1.4 四目标与 18 附件、源码和签名通过，本机三模式/全局出口/规则增改保存及重启恢复通过，现有系统代理未变；官网更新源仍为 0.1.2，详情见[进展](../progress-log.md#2026-10-26卡皮巴拉分流模式与自定义规则)；不含任意 YAML、外部规则集和 TUN |
| 桌面系统通知 | [通知铃铛](../desktop/capybara/src/Notifications.tsx)、[原生请求](../desktop/capybara/src-tauri/src/notices.rs)、既有 `/api/v1/notices` | 公开可见公告，无需登录；每页 20 条，五分钟/聚焦/打开刷新，详情/分页/本页已读；有限富文本和 HTTP(S) 外部链接 | [通知决定](../.agents/notes/implemented/feature/2026-10-26-capybara-notifications.md)；与官网同内容源，已读仅本机，红点只反映已加载公告，不新增 OS 推送；0.1.2 发布与官网分发完成，原生公开公告读取/刷新通过，证据见进展 |
| 桌面套餐购买 | [套餐页](../desktop/capybara/src/Plans.tsx)、[商店接口](../app/Http/Controllers/V1/Desktop/StoreController.php)、[原生桥](../desktop/capybara/src-tauri/src/store.rs) | 启动预取会话目录，切页保留卡片与所选周期；再次进入时超过一分钟在后台更新，失败自动重试；登录/设备绑定后下单、网页版共用钱包、最近 10 笔套餐抵扣与退回、待支付恢复、支付方式/手续费、浏览器或二维码、取消和开通同步；账户资料保留左下角 | [购买决定](../.agents/notes/implemented/feature/2026-10-25-capybara-store.md)、[接口回归](../tests/Feature/Desktop/StoreTest.php)；本地 Desktop 56 项 / 512 断言、前端 23 项、Rust 15 项通过；模拟 UI 明暗/760px/二维码通过；alpha.9 四目标发布、本机真实目录/周期与接口部署 Healthy 已验证，真实付款未执行；官网更新源独立，证据见进展 |
| 桌面应用蓝绿色图标 | [品牌素材](../desktop/capybara/BRAND.md)、[三平台图标](../desktop/capybara/src-tauri/icons) | alpha.5 复用 Tauri icon；满幅不透明正方形源图交由 macOS 遮罩，消除旧透明圆角图的灰色底板 | macOS 26.5 Finder 实际安装无灰框；前端 14 / 发布校验 2 项、Mac 打包与签名通过；alpha.5 四目标发布成功、18 附件摘要与四目标签名通过；证据见[进展](../progress-log.md#2026-10-25卡皮巴拉蓝绿色桌面图标)；官网副本独立维护 |
| 桌面注册账号 | [首页与弹窗](../desktop/capybara/src/App.tsx)、[官网授权页](../public/assets/desktop-login.js) | alpha.9 未登录可注册；固定官网注册表单、原返回标记及显式授权；沿用验证码/邀请码/注册策略，已有官网账号不静默切换 | [授权决定](../.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)；前端 25、网页 10、Rust 15、Desktop API 57 项/524 断言通过；本地注册表单跳转与新账号授权通过；alpha.9 四平台 Release、18 附件、生产 1c60394 和本机安装已验证，正式未登录注册跳转与已有账号保护通过；证据见[进展](../progress-log.md#2026-10-25卡皮巴拉客户端注册账号) |
| Windows 原生应用代理兼容 | [系统代理](../desktop/capybara/src-tauri/src/proxy.rs) | 当前用户Internet Settings使用统一回环mixed地址；0.1.9合并本机地址例外，原值/旧journal恢复并保留后改字段；详见[本机502进展](../progress-log.md#2026-10-27windows-本机调用502修复) | 0.1.9本地Rust56项、Windows61项和四目标构建通过，18附件Release、两域更新源、12文件摘要、4签名及10次Range已验证；用户确认Windows升级重连0.1.8仍报502，0.1.9现场请求待复验；[决定](../.agents/notes/implemented/bug-fix/2026-10-27-capybara-windows-proxy-compat.md)、[交付](../progress-log.md#2026-10-27windows-本机调用502修复)；0.1.8单地址修复保持，不改变DNS或TUN边界 |
| Windows 客户端连接诊断 | [PowerShell 工具](../scripts/capybara/README.md)、[Windows 5.1 CI](../.github/workflows/capybara-diagnostics.yml) | 复用0.1.5回环控制器，仅GET/探针与只读状态；不改系统代理/节点/证书，报告仅白名单字段与错误类别 | [决定](../.agents/notes/implemented/process/2026-10-26-capybara-windows-diagnostics.md)；本机及Windows 5.1各28项、真实控制器脱敏报告通过；美国01在用户Windows的根因待现场报告，不把本机测速误报或外接上游故障替代Windows结论 |
| 桌面正式版与授权写竞争恢复 | [授权服务](../app/Services/Client/ClientBrowserLoginService.php)、[并发回归](../tests/Feature/Desktop/BrowserLoginConcurrencyTest.php)、[更新界面](../desktop/capybara/src/Updates.tsx) | 0.1.0 正式版本；授权兑换完整回滚后最多重试五次，专用忙碌响应保留网页批准；每六小时发现新版并确认，帮助页保留查看更新 | [修复决定](../.agents/notes/implemented/bug-fix/2026-10-26-capybara-browser-sqlite-contention.md)；生产 02:06:41 锁竞争已定位，本地 Desktop 60/548、前端 30、脚本 12、Rust 16 通过；正式版四目标 Release 与 18 附件完成，生产 2ebf328 Healthy，12 个官网分发文件/正式下载页完成；本机 alpha.11 应用内升级至 0.1.0、授权登录及重开恢复、真实五套餐加载均通过，付款未执行；证据见[进展](../progress-log.md#2026-10-26卡皮巴拉授权修复与正式版) |
| 桌面浏览器授权登录 | [授权服务](../app/Services/Client/ClientBrowserLoginService.php)、[网页](../resources/views/client/browser-login.blade.php)、[原生账号](../desktop/capybara/src-tauri/src/account.rs) | 入口文案为“账号登录”（alpha.7）；alpha.10 去掉底部重复取消按钮，保留右上角关闭与 Esc，验收见[进展](../progress-log.md#2026-10-26卡皮巴拉登录弹窗简化)；批准成功自动关闭网页，浏览器受限时保留成功提示；d01331a 官网已上线，主备域资源与正式 Chrome 关闭验收通过，兼容 0.1.1；沿用 alpha.6 复用 taige.us 网页会话；五分钟、秘密摘要、显式批准、一次性兑换、取消；设备限额/封禁与系统凭据库保留 | [决定](../.agents/notes/implemented/feature/2026-10-25-capybara-browser-login.md)；后端 48 项 / 443 断言、网页授权 7 项、前端 15 项、Rust 13 项；隔离浏览器登录返回和兑换通过；alpha.7 四目标 Release、18 附件摘要与四目标签名通过；生产 e278451 已迁移并 Healthy，主备域发起/轮询/取消与网页脚本通过；本机 alpha.7 完成真实官网授权、账号登录，正常退出重开自动恢复且未弹钥匙串密码框。见[修复记录](../progress-log.md#2026-10-25修复账号登录提示服务端不支持)。 |
| macOS 桌面登录授权 | [凭据入口](../desktop/capybara/src-tauri/src/credentials.rs) | alpha.4 启动/后台静默访问钥匙串；按二进制摘要隔离条目，避免新版登录读取旧版受限记录 | [决定](../.agents/notes/implemented/bug-fix/2026-10-25-capybara-keychain-prompts.md)；前端 14 / Rust 11 / 发布校验 2 / 真实钥匙串 1 项通过，本机安装启动通过；更换构建需重新登录账号，锁定钥匙串仍需系统解锁；发布/官网分发分别见进展 |
| 桌面客户端认证与设备管理 | [DesktopRoute](../app/Http/Routes/V1/DesktopRoute.php)：`auth/*`、`devices/*`、`user/profile`、`client/config` | 认证接口限流；受保护接口经 `client.auth`，部分还需 `client.device`；[客户端服务](../app/Services/Client)、[ClientDevice](../app/Models/ClientDevice.php)、[ClientRefreshToken](../app/Models/ClientRefreshToken.php) | 刷新令牌轮换、设备解绑与限额；配置下载使用短期授权；[ClientAuthTest](../tests/Feature/Desktop/ClientAuthTest.php)、[ClientApiTest](../tests/Feature/Desktop/ClientApiTest.php) |
| 客户端下载与一键导入 | 公开 `/clients`；用户 `client/import` 见[用户路由](../app/Http/Routes/V1/UserRoute.php) | [下载视图](../resources/views/client/downloads.blade.php)、[ClientDownloadService](../app/Services/ClientDownloadService.php)、[下载清单](../.docker/downloads/manifest.json)；电脑默认卡皮巴拉 account 登录，手机/Clash 为第三方 subscription 导入 | [下载决定](../.agents/notes/implemented/feature/2026-10-23-capybara-client-downloads.md)、[回归](../tests/Feature/Desktop/ClientDownloadTest.php)；0.1.5 官网分发已完成：12 文件全量摘要、四目标旧公钥验签、主备域索引与 Range 通过；下载页部署 ec6d578 Healthy、文章 5 已同步，见[进展](../progress-log.md#2026-10-26卡皮巴拉015官网更新分发)；首页/下载 17 项 153 断言、教程同步 4 项通过，平台推荐、暗色/窄屏、退出清理已浏览器验收；41a957f 已部署 Healthy，5 包主站全量摘要和两域 Range 验证通过，文章 5 已同步；证据见进展 |
| 知识库、公告与工单 | 用户路由的 `knowledge/*`、`notice/*`、`ticket/*`；后台相应管理路由 | [KnowledgeController](../app/Http/Controllers/V1/User/KnowledgeController.php)、[TicketService](../app/Services/TicketService.php)，[Knowledge](../app/Models/Knowledge.php)、[Notice](../app/Models/Notice.php)、[Ticket](../app/Models/Ticket.php) | 知识库按语言、显示状态和有效订阅处理内容；修改时覆盖登录、无有效订阅、普通用户与管理员；本次未执行专项业务验收 |
| 工单通知方向 | 管理员回复；用户新建与回复；Telegram 插件工单通知 | [TicketService](../app/Services/TicketService.php)、[用户控制器](../app/Http/Controllers/V1/User/TicketController.php)、[SendEmailJob](../app/Jobs/SendEmailJob.php)、[工单邮件回归](../tests/Feature/Mail/TicketCreatedNotificationTest.php) | 新工单提交后逐个通知未封禁、有效邮箱的管理员，纯文本转义、邮箱去重，每张工单独立通知；管理员回复发客户邮箱，按客户 30 分钟去重；客户后续回复仅保留可选 Telegram，无新增邮件。本地/CI 邮件 27 项 / 170 断言通过，双架构镜像及 c627c67 生产部署成功，真实工单入箱未验。见[决定](../.agents/notes/implemented/feature/2026-11-03-ticket-created-admin-email.md)、[实施记录](../progress-log.md#2026-11-03新工单通知管理员邮箱) |
| 节点、机器、路由与热同步 | 后台 `server/manage`、`server/machine`、`server/route`；[节点路由](../app/Http/Routes/V2/ServerRoute.php) | [ServerService::buildNodeConfig](../app/Services/ServerService.php)输出 routes、custom_outbounds、custom_routes；[ServerObserver](../app/Observers/ServerObserver.php)通知变更；[Server](../app/Models/Server.php)、[ServerMachine](../app/Models/ServerMachine.php) | 节点接口经 `server`；机器接口由 [MachineController](../app/Http/Controllers/V2/Server/MachineController.php)校验机器 ID、token 和启用状态。配置下发成功不等于网络路径可用；[2026-10-21 显隐与用途核对](../progress-log.md#2026-10-21节点显隐与闲置记录核对)：53 条均有用途，show 控制订阅可见，enabled 控制机器下发，隐藏后端不可按开关关闭误删。[节点清理](../.agents/notes/implemented/simplification/2026-11-22-remove-retired-node-rows.md)核对停用节点、保留子节点、固定池、监控和保护器清单 |
| 自建美国出口按套餐分离 | [退租决定](../.agents/notes/implemented/architecture/2026-10-28-owned-us-retirement.md)、[固定出口运维](./zh-CN/installation/dedicated-exits.md) | 四档普通美国为 #324/#323（216.36.108.128、192.220.24.147），固定池仅 #14（216.36.108.173）；监控组6、固定容量5；其余美国撤权 | 一个既有绑定已迁移，五档订阅/37项代理拒绝/9项撤权通过；30账号/5套餐/55订单对照一致；七条自建探针与入口采集，最终固定健康，NAS仍有间歇超时；配置停用不代表服务商自动续费已关闭 |
| 节点域名与面板隔离 | [域名决定](../.agents/notes/implemented/architecture/2026-10-22-independent-node-domain.md)、[入口运维](./zh-CN/installation/vpn-stage1.md) | 主入口 node.lumavia.fyi DNS-only；七云 edge.lumavia.fyi 经 CF 严格 TLS；复用 Server 的 host/SNI/WS Host、原入口监控 ID 与全部路由 | 同事务更新 74 条源/别名/停用记录；58 条实际线路与 8 项订阅验收通过，四档 14/22/34/47、普通美国 2 / 独享池 11 保持；旧域名兼容，面板与订阅仍为 taige.us |
| 节点短名称与美国家宽倍率 | [命名决定](../.agents/notes/implemented/simplification/2026-10-22-node-names-and-residential-rate.md)、[节点映射](../.docker/node-presentation.json) | 国家稳定编号、倍率及可选属性；13 个自建美国的后端/公有源/固定别名统一 2×；纯配置不触发节点重启 | 71 名称、39 倍率记录；四档两格式 8 项订阅唯一性通过，实际代理字节与 1×/2× 计费相符；属性来源明确，原权限/协议与固定健康规则保留 |
| 已退役的第三方拓展线路 | [实施决定](../.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)、[运维](./zh-CN/installation/upstream-extension.md)、[分配清单](../.docker/upstream/allocation.json) | [全部退役](../.agents/notes/implemented/simplification/2026-11-22-retire-third-party-routes.md)。独立运维操作可在零引用时删除机器 21 的禁用登记。以下为历史范围：机器 21、41 对公开/后端，普通组累计 1–4 + 监控 6；复用 custom_outbounds/custom_routes 和 rate；面板常驻探针 2 的[退役范围](../.agents/notes/implemented/simplification/2026-11-22-retire-extension-probe.md) | 已发布累计 8/16/28/41，加自建 6 为 14/22/34/47；独享排除；接入时 41 HTTPS、33 UDP、42 拒绝、8 订阅检查通过；8 条 UDP 受限、4 条轻量 2 Mbps，元数据变化自动撤下后复验恢复；10-26 部分外接出站公钥校验拒绝及 TCP 超时见[诊断](../progress-log.md#2026-10-26外接节点测速失败排查)，当时生产旧版 JSON 指纹保护未检测运行时 TLS 公钥；新版现已部署，见运行时保护器项；10-27原始订阅全量41条入口39通过、本机复核28通过，该次两条韩国超时/解析异常；5提示不算线路，该次复测当时生产未改；最新授权恢复见下一项，历史见[逐项复测](../progress-log.md#2026-10-27供应商原始订阅41条全量复测)；原8条生产旧pin/旧IP差异见[单变量对照](../progress-log.md#2026-10-27供应商原始订阅与生产固定出站对照) |
| 历史外接线路人工恢复与验收 | [只读准备](../.docker/upstream/prepare.py)、[受限维护](../.docker/upstream/maintain.py)、[最终账本](../.docker/upstream/finalizer.py)、[公开验收/映射同步](../.docker/upstream/finalizer_acceptance.py) | 机器21及批准41对ID；显式候选/有限修复链、完整状态与来源绑定、在线备份、原初字段回退；不自动采信 | 本次39条修复发布前后各78次HTTPS通过，另2条最终4次通过，最终41/41；28条AnyTLS映射已同步，旧metadata清单/自然执行恢复。这是05:59的恢复结果；09:24已部署自动runtime，后续5条异常撤下，不能保证长期稳定；见[进展](../progress-log.md#2026-10-27生产外接线路人工恢复)、[决定](../.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md) |
| 运行时保护器入口检测部署 | [专用检测](../.docker/upstream/entry_identity.py)、[限定部署](../.docker/upstream/deploy_runtime.py)、[工作流](../.github/workflows/upstream-runtime-deploy.yml) | 面板固定批准28条、入口仅证书握手；非root forced-command SSH、固定host key、nonce/摘要/完整结果校验；失败关闭、无自动采信 | 09:24已启用，28项身份结果26通过、2传输失败；加来源变化合计5条撤下，新加坡合成错误pin拒绝；09:27公开36条双HTTPS全部通过，另5条实际拒绝；09:29自然定时执行再次成功；不改节点身份或转发服务，保留原代码回退，见[进展](../progress-log.md#2026-10-27新版运行时保护器部署) |
| 已停用的外接 AnyTLS 公钥保护 | [guard.py](../.docker/upstream/guard.py)、[只读命令与输入契约](./zh-CN/installation/upstream-extension.md#运行时-anytls-公钥检查) | approved.private + allocation.json 限定两层 ID；既有受限 pinned.private 指定固定 IP/端口/SNI/旧 SPKI；28 条 AnyTLS，独立于元数据宽限 | 失败只进入原撤下事务；不采信、不自动恢复、不输出端点或公钥；[回归](../tests/Upstream)、[CI](../.github/workflows/upstream-guard.yml)、[决定](../.agents/notes/implemented/architecture/2026-10-21-tiered-upstream-route-family.md)；25项回归、专项CI/笔记CI及镜像构建通过；本机新加坡两条旧 pin 检测均拒绝，后续生产入口只读28/28身份通过、映射已人工同步；自动守护新版已于10-27部署，当前故障与验收见前项；早期检测见[进展](../progress-log.md#2026-10-26运行时-anytls-公钥身份检测) |
| 荷兰与罗马尼亚普通套餐出口 | [欧洲节点运维](./zh-CN/installation/europe-nodes.md)、[共用接入决策](../.agents/notes/implemented/architecture/2026-10-21-friendhosting-japan-node.md) | 荷兰 #356 → #355 / 机器 #19，罗马尼亚 #358 → #357 / 机器 #20；原 TLS 入口 → 各自 /32 WireGuard；两层仅组 1–4 | 两台实际 HTTPS / UDP、身份拒绝与 20 项订阅权限检查通过；接入时普通节点数 17/18/19/20，独享两条；后续美国拆分后普通各 6 条，探针 17 条、入口隧道 16 条；持续结果见进展记录 |
| 日本普通套餐出口 | [日本节点运维](./zh-CN/installation/japan-node.md)、[接入决策](../.agents/notes/implemented/architecture/2026-10-21-friendhosting-japan-node.md) | 公开 #354 → 隐藏后端 #353 / 机器 #18；原入口 TLS → WireGuard → 日本；两层均仅组 1–4，不接固定出口池 | 三普通账号 HTTPS / 日本出口与 UDP DNS、独享及无效身份拒绝通过；日本接入时套餐节点数 15/16/17/18，原节点参数不变；当时 18 条质量探针和 14 条隧道映射，持续采样另验 |
| 节点与机器监控覆盖 | 后台服务器详情的 1–24h 负载趋势、节点状态；[覆盖核对](../progress-log.md#2026-10-18节点稳定性监控覆盖核对) | [机器上报](../app/Http/Controllers/V2/Server/MachineController.php)保存资源与速率历史；[Server](../app/Models/Server.php)公开子节点读取父后端心跳；[掉线命令](../app/Console/Commands/CheckServer.php)未在主调度表注册 | 2026-10-18 后台 14 台在线、资源上报正常；新入口未列入机器管理。尚未确认面向用户网络、逐公开节点的持续全链路探测和通知闭环，后端在线不等于入口可用 |
| 自有香港入口与美国出口 | [香港入口运维](./zh-CN/installation/hong-kong-ingress.md)、[架构决策](../.agents/notes/implemented/architecture/2026-10-17-owned-hk-wireguard-ingress.md) | 复用 Server / ServerMachine / parent_id 与现有用户 UUID；香港 Nginx TLS 443 → WireGuard → 独立节点后端；防火墙仅开放隧道或回环访问 | 13 条香港入口、4 条 CF 备用；套餐节点数 14/15/16/17；真实 HTTPS、UDP DNS、无效身份拒绝和原服务检查已通过。订阅与隔离细项以 [progress-log](../progress-log.md) 的运行记录为准 |
| VPN 第一阶段替换与 SSH 加固 | [第一阶段运维](./zh-CN/installation/vpn-stage1.md)、[替换决策](../.agents/notes/implemented/architecture/2026-10-17-stage1-replacement.md) | 原入口域名保留，新机 TLS → 独立 WireGuard → 原 13 个后端；公钥 SSH、Fail2ban、默认拒绝入站防火墙；复用现有公开 ID、parent_id、用户身份和权限组 | 切换前按新 IP、切换后按域名完成 13 条 HTTPS 出口和 UDP DNS；无效身份拒绝、套餐数量、CF 备用及端口隔离通过。旧入口可回退，模板兼容、长期稳定性和大陆速度另行验收 |
| 专属出口、容量与故障迁移 | 订单开通和订阅获取；[PrepareDedicatedPlan](../app/Console/Commands/PrepareDedicatedPlan.php)、[CheckDedicatedExits](../app/Console/Commands/CheckDedicatedExits.php) | [DedicatedExitService](../app/Services/DedicatedExitService.php)、[健康检查](../app/Services/DedicatedExitHealthService.php)，[DedicatedExit](../app/Models/DedicatedExit.php)、[DedicatedAssignment](../app/Models/DedicatedAssignment.php) | 复用每出口五账号、下单预留、取消释放和备用出口迁移；[专属出口测试](../tests/Feature/Dedicated)覆盖容量、隔离、失败与并发；线上库存和健康状态需实时检查 |
| 自建固定出口池 | `dedicated:attach-owned` 默认预览，`--apply` 应用；Production Deploy 定向运维 | [接入命令](../app/Console/Commands/AttachOwnedDedicatedExits.php)、共享后端授权、指定探针的 HTTPS 与出口 IP；管理员运维 | 普通美国已拆分为两条，固定池其余 11 出口仅给分配账号与监控组；每出口五账号，总销售上限不自动扩大；[验收测试](../tests/Feature/Dedicated/OwnedDedicatedExitTest.php)与[运维说明](./zh-CN/installation/dedicated-exits.md) |
| 插件与配置 | [管理路由](../app/Http/Routes/V2/AdminRoute.php)、[PluginServiceProvider](../app/Providers/PluginServiceProvider.php) | [PluginManager](../app/Services/Plugin/PluginManager.php)、[HookManager](../app/Services/Plugin/HookManager.php)、[SettingService](../app/Services/SettingService.php)，插件目录与数据库配置 | 沿用插件启停、迁移与钩子机制；持久化插件目录与镜像内容需分别核对；[插件开发说明](./en/development/plugin-development-guide.md) |
| 运维、构建与部署 | [xboard 管理脚本](../.docker/production/xboard.sh)、[Docker CI](../.github/workflows/docker-publish.yml)、[手动生产工作流](../.github/workflows/deploy-production.yml) | 主线构建 amd64/arm64 镜像，SOURCE_COMMIT 锁定源码；手动选择 inspect/inspect-mail/deploy/install-cli，可指定完整 image_revision；迁移前必须与实际镜像一致 | [操作测试](../tests/Operations/test_xboard_manager.py)、[操作检查 CI](../.github/workflows/server-manager-check.yml)；更新后需核验运行镜像 revision 与页面 Git 版本。当前无 GitHub Release/安装包发布工作流 |
| Actions 失败通知与生产状态区分 | [订单回归 CI](../.github/workflows/order-queue.yml)、[生产运维](../.github/workflows/deploy-production.yml)、[上游维护](../.github/workflows/upstream-maintenance.yml)、[运行时部署](../.github/workflows/upstream-runtime-deploy.yml) | push/PR回归与workflow_dispatch操作分别判断；运行标题显示operation/分支，上游流程文件改动触发专项回归；生产须核对实际服务、镜像及业务结果 | [10/27复核](../progress-log.md#2026-10-27actions-部署与维护失败复核)：旧实现故障已有修复，预检真实异常仍失败关闭；现场status与维护检查成功，5条上游线路保持撤下。历史通知不能代替现态，工作流成功不代表全部线路可用 |
| 能力核对、决策与进展 | [README](../README.md)、[progress-log](../progress-log.md)、[决策说明](./AGENT_NOTES.md) | [项目规则](../AGENTS.md)、[workflow.py](../.agents/workflow.py)、[安装清单](../.agents/workflow-install.json)、[笔记 CI](../.github/workflows/agent-workflow.yml) | Python 3.9+、Bun；`doctor` 检查完整性，`verify` 检查结构、相对链接和归档封印；不替代业务验收或自动配置分支保护 |
| 节点质量探针 | 侧栏节点质量完整页面 `#/?page=node-quality`、更新时间及刷新错误提示、页面内历史明细（仪表盘无重复卡片）；`/<安全路径>/node-probes`；`probes:create` | 管理 API 使用 admin/log；agent 使用独立哈希令牌，仅获取自身配置及上报指定节点。NodeProbeService、SingBox 出站复用、五张探针表；NAS Python + sing-box | 双目标 HTTPS、上下行完整字节、过期/故障/恢复、24h 明细/30d 汇总；独立监控账号、无直连回退。见[运维文档](./zh-CN/installation/node-probes.md)、[决策](../.agents/notes/implemented/feature/2026-10-18-node-quality-probes.md)、`tests/Feature/Probes` 与 `tests/Probes`；NAS 探针 1.1.0 已接入正式后台；[页面简化决策](../.agents/notes/implemented/simplification/2026-10-18-node-quality-page.md)，实际验收状态见进展记录 |

| 第一段入口分层监控 | 节点质量页入口卡片、逐节点隧道列、页面内入口历史；`probes:ingress` | [IngressProbeService](../app/Services/Probes/IngressProbeService.php)、独立入口表与采样表；NAS HTTPS 直连健康任务；[只读采集器](../tools/ingress-monitor/monitor.py)复用机器资源上报 | 显式节点/隧道映射，入口检测与完整代理统计隔离；资源 180 秒过期，入口明细 24h，隧道只存最新轮；生产覆盖 13 条入口线路，4 条 CF 备用不误绑定；[文档](./zh-CN/installation/node-probes.md#第一段入口机器资源与出口隧道)、[决策](../.agents/notes/implemented/feature/2026-10-19-ingress-observability.md)，生产状态见进展记录 |

| 订单作业失败与后台专属分配 | 仪表盘「作业详情」、后台 `order/assign`、`system/getHorizonFailedJobs` | [OrderController](../app/Http/Controllers/V2/Admin/OrderController.php)在事务内复用专属容量预留；[SystemController](../app/Http/Controllers/V2/Admin/SystemController.php)按 Horizon 索引分页；管理员鉴权 | [OrderHandleJob](../app/Jobs/OrderHandleJob.php)识别出口等待并保留订单，5 分钟后由调度重试，其他异常仍报错。零元分配也需预留；测试见 `tests/Feature/Dedicated`、`tests/Feature/Operations`；[排查决策](../.agents/notes/implemented/bug-fix/2026-10-19-dedicated-admin-order-failures.md) |

## 验证入口

仅运行改动相关的检查，记录实际结果；以下是入口，不代表本次已全部执行。

```bash
python3 .agents/workflow.py doctor
python3 .agents/workflow.py verify
# PHP 业务改动：先准备 composer 依赖及测试运行时
php vendor/bin/phpunit
# 服务器管理脚本改动
bash -n .docker/production/xboard.sh
shellcheck .docker/production/xboard.sh
python3 -m unittest discover -s tests/Operations -v
```

[`phpunit.xml`](../phpunit.xml) 使用测试环境、SQLite 内存库、array 缓存和 sync 队列。根 [`package.json`](../package.json) 没有前端构建脚本；前端或子模块变更需按其实际工程验证。当前依赖以 [`composer.json`](../composer.json) 的 PHP ^8.2、Laravel ^12.0 为准。


### 支付成本核验（2026-11-13）

[订单结算](../app/Http/Controllers/V1/User/OrderController.php)与 [Stripe 插件](../plugins/Stripe/Plugin.php)复用既有 CNY 收款分支，当前生产两层成本均归零、不经过美元报价。真实运行收银台 CNY 990 分与标价 ¥9.90 一致、微信/银行卡可用，验证链接已过期；[运维脚本](../.docker/production/checkout-no-surcharge.php)保留通道备份和旧 USD 会话检查，见[决定](../.agents/notes/implemented/feature/2026-11-13-checkout-no-surcharge.md)与[进展](../progress-log.md#2026-11-13取消支付加价并按人民币标价收款)。


### taige 支付宝独立通道（2026-11-16）

生产通道 3「支付宝（taige）」复用 StripeCheckout/CNY 原价，独立账户、密钥和回调；原 Raymi 微信/银行卡通道保留。[配置脚本](../.docker/production/provision-taige-alipay.php)和[手动工作流](../.github/workflows/stripe-alipay-provision.yml)先备份、配置停用通道、验证真实未付款 Checkout 后启用；公开签名校验失败停用本次新通道。[测试](../tests/Feature/Payments/TaigeProvisioningTest.php)覆盖幂等、原通道保留、金额异常过期和回调失败停用。

生产接入及独立只读回读成功：CNY 990/3200、支付宝、指定 PMC、正确/错误签名均通过；不代表真实付款或到账。见[决定](../.agents/notes/implemented/feature/2026-11-16-taige-alipay-channel.md)。


微信支付跟进：2026-11-16 taige 账户仍受资格限制，旧补件任务已关闭拒绝；已获用户授权联系 Stripe 人工并建立邮件复核工单。此为账户资格处理，尚未改变通道或开通微信；继续使用既有 Raymi 微信通道，见[进展](../progress-log.md#2026-11-16taige-微信支付人工复核)。


### 客户端配置完整性诊断（2026-11-16）

[配置下载](../desktop/capybara/src-tauri/src/account.rs)沿用[服务端摘要](../app/Services/Client/ClientConfigService.php)与[ETag 响应](../app/Http/Controllers/V1/Desktop/ClientController.php)。现有正确/错误摘要回归通过，两路 health 正常；故障请求尚未取得，不能确认摘要头或正文问题。见[排查进展](../progress-log.md#2026-11-16客户端配置完整性排查)。

<!-- proxy-workspace-20261118:start -->
### 家宽代理预览与双协议独立端点（2026-11-18）

- [预览入口](../docs/previews/proxy-workspace/index.html)以hash路由提供概览、详情和客户端；[脚本](../docs/previews/proxy-workspace/preview.js)仅处理内存示例数据，支持协议/复制/筛选/导出/模拟购买续费和连接。无真实账号、API、凭据或系统代理操作；[设计决定](../.agents/notes/implemented/feature/2026-11-18-residential-proxy-workspace.md)。
- [管理脚本](../.docker/proxy-endpoints/manage.py)限定两台服务器，各十个20001–20010公网TCP端口，经GOST独立服务级限速转发至回环sing-box mixed认证。原Xboard库存、五名额固定出口、订单和配额未改；新端点尚无用户销售权益接口。[真实验收](../.docker/proxy-endpoints/verify.py)、[并发限速测试](../tests/ProxyEndpoints/test_bandwidth.py)、[独立公网验收快照](../.docker/proxy-endpoints/acceptance-20261118.json)和[运维](../.docker/proxy-endpoints/README.md)分别记录；[部署决定](../.agents/notes/implemented/architecture/2026-11-18-dual-protocol-proxy-endpoints.md)。
- 两台20端点已运行，独立公网260项及重启后各10组验证通过；Mac直连存在超时。原线路回归本次相关#322通过，但#325/#392失败，见[进展](../progress-log.md#2026-11-18家宽代理预览与双协议端点)。界面预览不等于正式网页或原生客户端已上线。
<!-- proxy-workspace-20261118:end -->
<!-- local-review-20261118 -->
### 本地体验入口（2026-11-18）

现有官网/后台使用独立 SQLite、Redis、Horizon 在 127.0.0.1:8088 运行，测试登录、套餐和余额结算通过。桌面 Vite 1420 提供既有开发模拟桥接；原生 0.1.14 构建成功，账号源仍在线上。新增家宽代理仍位于 `docs/previews/proxy-workspace`，尚未接入正式官网或客户端。见[本地验收](../progress-log.md#2026-11-18本地完整体验环境)。
<!-- /local-review-20261118 -->
<!-- proxy-sales-20261118:start -->
### 家宽代理正式业务（2026-11-18）

官网用户菜单「家宽代理」→ `/#/proxies`；[共用组件](../desktop/capybara/src/Proxies.tsx)通过用户 / 客户端认证 API 读取本人资产，复用既有订单收银台。[销售服务](../app/Services/ResidentialProxyService.php)与[迁移](../database/migrations/2026_11_18_000001_create_residential_proxies.php)提供独立库存、事务预留和订单类型，禁止覆盖 VPN 权益；[节点代理](../.docker/proxy-endpoints/agent.py)以短租约管理固定端口认证。[原生连接](../desktop/capybara/src-tauri/src/residential.rs)从可信 API 重新获取配置，不接受前端传入认证或任意地址。库存运维使用 `proxy:inventory` 和 [生产工作流](../.github/workflows/proxy-sales-production.yml)；[测试](../tests/Feature/ResidentialProxy)覆盖账务、归属及并发。生产发布状态见[进展](../progress-log.md#2026-11-18家宽代理正式接入)。
生产已开放双机 20 个端点；客户端 0.1.16、官网购买和双协议连接共用同一资产。代理限 TCP，未承诺 UDP 或独享物理带宽；到期端点保留用户归属，不自动复售。
用户中心最终入口为「家宽代理」→ `/#/proxies`，菜单内切换不再离开原布局；[宿主路由](../theme/Xboard/patches/proxy-route.js)管理 React 挂载/卸载与资源重试，[构建器](../desktop/capybara/scripts/build-proxy-web.mjs)固定资源摘要并核对上游 Vue 宿主。旧 `/proxies` 仅为兼容重定向。见[整合决定](../.agents/notes/implemented/feature/2026-11-18-proxy-panel-integration.md)。
<!-- proxy-sales-20261118:end -->
