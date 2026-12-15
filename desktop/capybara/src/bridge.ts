import { invoke, isTauri } from "@tauri-apps/api/core";
import type { UpdateView } from "./Updates";
import type { NodeView } from "./nodes";
import {
    routingPreview,
    routingPreviewRoutes,
    selectPreviewGlobal,
} from "./routing-preview";
import { emptyView, type View } from "./model";
export const native = isTauri();
export const preview =
    import.meta.env.DEV && !native
        ? new URLSearchParams(location.search).get("preview")
        : null;
let demo: View = {
    ...emptyView,
    logged_in: true,
    profile: { name: "卡皮巴拉", email: "preview@example.invalid" },
    subscription: {
        status: "active",
        plan_name: "标准套餐",
        expires_at: "2026-11-23T00:00:00Z",
        traffic: {
            total_bytes: 200 * 1073741824,
            used_bytes: 36.8 * 1073741824,
            remaining_bytes: 163.2 * 1073741824,
            reset_at: "2026-11-01T00:00:00Z",
        },
        registered_device_count: 1,
        registered_device_limit: 3,
    },
    synced_at: Math.floor(Date.now() / 1000),
    platform: "macos",
};
if (preview === "exhausted")
    demo = {
        ...demo,
        subscription: {
            ...demo.subscription!,
            status: "traffic_exhausted",
            traffic: {
                ...demo.subscription!.traffic,
                used_bytes: 200 * 1073741824,
                remaining_bytes: 0,
            },
        },
    };
if (preview === "offline") demo = { ...demo, sync_error: "账号服务连接失败" };
if (preview === "keychain")
    demo = { ...emptyView, platform: "macos", session_needs_unlock: true };
if (preview === "store-guest" || preview === "invite-guest")
    demo = { ...emptyView, platform: "macos" };
if (preview === "win-tun")
    demo = {
        ...demo,
        platform: "windows",
        capture_mode: "tun",
        tun_elevated: false,
        tun_fault: null,
    };
let demoNodes: NodeView = {
    revision: 1,
    loading: false,
    error: null,
    testing: false,
    delays: {},
    subscription_synced_at:
        demo.logged_in && demo.subscription?.status === "active"
            ? Math.floor(Date.now() / 1000)
            : null,
    subscription_interval_seconds: 3600,
    routes:
        demo.logged_in && demo.subscription?.status === "active"
            ? [
                  {
                      group: "卡皮巴拉",
                      selected: "自动选择",
                      choices: [
                          "自动选择",
                          "美国01｜2×｜家宽",
                          "日本01｜1×",
                          "香港01｜1×",
                      ],
                  },
              ]
            : [],
};
if (preview === "home-many") {
    demoNodes.routes = [
        {
            group: "默认连接",
            selected: "自动选择",
            choices: [
                "自动选择",
                ...Array.from(
                    { length: 30 },
                    (_, i) =>
                        `日本${String(i + 1).padStart(2, "0")}｜1×｜用于验证长节点名称和列表滚动的测试线路`,
                ),
            ],
        },
        {
            group: "影音分流",
            selected: "香港影音",
            choices: ["香港影音", "美国影音"],
        },
    ];
}
let demoUpdate: UpdateView = {
    phase:
        preview === "update" || preview === "update-deb"
            ? "available"
            : "current",
    last_checked: Math.floor(Date.now() / 1000),
    release:
        preview === "update" || preview === "update-deb"
            ? {
                  version: "0.1.4",
                  notes: "优化连接体验。\n修复已知问题，提升稳定性。",
              }
            : null,
    prompt: preview === "update" || preview === "update-deb",
    downloaded: 0,
    total: null,
    error: null,
    manual_install: preview === "update-deb",
};
let demoDesktop = { autostart_enabled: false, background_available: true };
// Mirrors the native flow: connected at once, the line probe finishes in the background.
let previewCheckTimer: ReturnType<typeof setTimeout> | undefined;
function resetPreviewCheck() {
    clearTimeout(previewCheckTimer);
    demo = { ...demo, connection_checking: false, connection_error: null };
}
function checkPreviewTunPermission() {
    if (demo.capture_mode === "tun" && demo.tun_elevated === false) {
        demo = { ...demo, tun_fault: "elevation_required" };
        throw {
            code: "TUN_ELEVATION_REQUIRED",
            message:
                "本机 TUN 需要管理员权限。请点击“以管理员身份重启”，允许系统授权后再连接。",
        };
    }
}
function previewConnect() {
    checkPreviewTunPermission();
    if (demo.connection === "connected") return;
    demo = {
        ...demo,
        tun_fault: null,
        connection: "connected",
        connection_error: null,
        connection_checking: true,
    };
    previewCheckTimer = setTimeout(() => {
        if (demo.connection === "connected")
            demo = {
                ...demo,
                connection_checking: false,
                connection_error:
                    preview === "check-error"
                        ? "线路暂时无法访问检测站点，可切换线路或重试"
                        : null,
            };
    }, 2500);
}
export async function command<T = View>(
    name: string,
    args?: Record<string, unknown>,
): Promise<T> {
    if (native) return invoke<T>(name, args);
    if (preview) {
        if (name === "set_capture_mode") {
            if (demo.connection === "connected")
                throw { message: "请先断开，再切换接管方式" };
            demo = {
                ...demo,
                capture_mode: args?.mode === "tun" ? "tun" : "system",
            };
            return structuredClone(demo) as T;
        }
        if (name === "restart_as_admin") {
            if (demo.platform !== "windows" && demo.tun_elevated == null)
                throw { message: "当前系统无需以管理员身份重启" };
            await new Promise((resolve) => setTimeout(resolve, 180));
            demo = {
                ...demo,
                tun_elevated: true,
                tun_fault: null,
            };
            return structuredClone(demo) as T;
        }
        if (name === "fetch_notices") {
            const { noticePreview } = await import("./notice-preview");
            return (await noticePreview(preview, Number(args?.page || 1))) as T;
        }
        if (name === "open_notice_link") return undefined as T;
        if (name === "invite_request") {
            const { invitePreview } = await import("./invite-preview");
            return invitePreview(
                preview,
                String(args?.action),
                Number(args?.page || 1),
            ) as T;
        }
        if (name === "desktop_settings" || name === "set_autostart") {
            if (name === "set_autostart")
                demoDesktop = {
                    ...demoDesktop,
                    autostart_enabled: args?.enabled === true,
                };
            return structuredClone(demoDesktop) as T;
        }
        if (name === "store_request") {
            const { storePreview } = await import("./store-preview");
            return (await storePreview(
                preview,
                String(args?.action),
                args?.payload as Record<string, unknown>,
            )) as T;
        }
        if (
            [
                "update_snapshot",
                "check_updates",
                "dismiss_update",
                "show_update",
                "install_update",
            ].includes(name)
        ) {
            if (name === "dismiss_update") demoUpdate.prompt = false;
            if (name === "check_updates" || name === "show_update")
                demoUpdate.prompt = !!demoUpdate.release;
            if (name === "install_update")
                demoUpdate = {
                    ...demoUpdate,
                    phase: "error",
                    error: "这是模拟预览，不会下载或安装更新。",
                };
            return structuredClone(demoUpdate) as T;
        }
        if (name === "routing_snapshot" || name === "save_routing") {
            const ready =
                demo.logged_in && demo.subscription?.status === "active";
            const result = routingPreview(name, args, ready, demoNodes.routes);
            if (name === "save_routing") {
                resetPreviewCheck();
                demoNodes.revision++;
            }
            return result as T;
        }
        if (name === "set_subscription_interval") {
            const seconds = Number(args?.seconds);
            if (![1800, 3600, 10800, 21600, 43200, 86400].includes(seconds))
                throw { message: "请选择支持的更新周期" };
            await new Promise((resolve) => setTimeout(resolve, 200));
            demoNodes.subscription_interval_seconds = seconds;
            demoNodes.revision++;
        }
        if (name === "refresh_subscription") {
            if (!demo.logged_in || demo.subscription?.status !== "active")
                throw { message: "请登录并确认套餐可用后更新订阅" };
            demoNodes.loading = true;
            demoNodes.revision++;
            await new Promise((resolve) => setTimeout(resolve, 500));
            demoNodes.loading = false;
            demoNodes.revision++;
            if (preview === "subscription-error") {
                demoNodes.error = "订阅更新失败，请稍后重试";
                throw { message: demoNodes.error };
            }
            resetPreviewCheck();
            demoNodes.error = null;
            demoNodes.subscription_synced_at = Math.floor(Date.now() / 1000);
            demoNodes.delays = {};
        }
        if (
            [
                "nodes_snapshot",
                "refresh_subscription",
                "set_subscription_interval",
            ].includes(name)
        )
            return structuredClone({
                ...demoNodes,
                routes: routingPreviewRoutes(demoNodes.routes),
            }) as T;
        if (name === "test_nodes") {
            demoNodes.testing = true;
            demoNodes.revision++;
            const names = [
                ...new Set(demoNodes.routes.flatMap((r) => r.choices)),
            ];
            demoNodes.delays = Object.fromEntries(
                names.map((n) => [n, { status: "pending", ms: null }]),
            );
            demoNodes.entries = Object.fromEntries(
                names.map((n) => [n, { status: "ok", ms: 24 }]),
            );
            names.forEach((n, i) =>
                setTimeout(
                    () => {
                        demoNodes.delays[n] =
                            i === 2
                                ? { status: "超时（12 秒）", ms: null }
                                : i === 1
                                  ? { status: "slow", ms: 6200 }
                                  : { status: "ok", ms: 35 + i * 22 };
                        demoNodes.testing = i < names.length - 1;
                        demoNodes.revision++;
                    },
                    (i + 1) * 350,
                ),
            );
            return structuredClone(demoNodes) as T;
        }
        if (name === "connect") previewConnect();
        if (name === "disconnect") {
            resetPreviewCheck();
            demo = { ...demo, connection: "disconnected" };
        }
        if (name === "select_route" || name === "select_and_connect") {
            await new Promise((resolve) => setTimeout(resolve, 180));
            if (name === "select_and_connect") checkPreviewTunPermission();
            resetPreviewCheck();
            if (args?.group === "GLOBAL")
                selectPreviewGlobal(String(args?.name));
            demoNodes.routes = demoNodes.routes.map((r) =>
                r.group === args?.group
                    ? { ...r, selected: String(args?.name) }
                    : r,
            );
            demoNodes.revision++;
            const nodes = {
                ...demoNodes,
                routes: routingPreviewRoutes(demoNodes.routes),
            };
            if (name === "select_and_connect") {
                previewConnect();
                return structuredClone({ view: demo, nodes }) as T;
            }
            return structuredClone(nodes) as T;
        }
        if (name === "begin_browser_login")
            demo = {
                ...demo,
                browser_login: {
                    registration: args?.registration === true,
                    phase: "waiting",
                    expires_at: Math.floor(Date.now() / 1000) + 300,
                    error: null,
                },
            };
        if (name === "cancel_browser_login")
            demo = { ...demo, browser_login: null };
        if (name === "logout") {
            resetPreviewCheck();
            demo = { ...emptyView };
            demoNodes = {
                ...demoNodes,
                revision: demoNodes.revision + 1,
                routes: [],
                entries: {},
                delays: {},
                testing: false,
                subscription_synced_at: null,
            };
        }
        if (name === "restore_session")
            throw { message: "这是模拟预览，不会访问系统钥匙串。" };
        if (name === "open_link") return undefined as T;
        return structuredClone(demo) as T;
    }
    if (name === "snapshot") return { ...emptyView } as T;
    if (name === "routing_snapshot")
        return routingPreview(name, args, false, []) as T;
    if (name === "nodes_snapshot")
        return {
            revision: 0,
            routes: [],
            loading: false,
            error: null,
            testing: false,
            delays: {},
            subscription_synced_at: null,
            subscription_interval_seconds: 3600,
        } as T;
    if (name === "open_link") {
        const urls: Record<string, string> = {
            account: "https://capybarago.uk/#/dashboard",
            plans: "https://capybarago.uk/#/plan",
            support: "https://capybarago.uk/#/ticket",
            register: "https://capybarago.uk/#/register",
            navigation: "https://capybarahub.fyi/",
            releases:
                "https://github.com/nanashiwang/Xboard/releases?q=capybara",
        };
        const url = urls[String(args?.target)];
        if (url) window.open(url, "_blank", "noopener,noreferrer");
        return undefined as T;
    }
    throw { message: "这是界面预览，请在卡皮巴拉桌面应用内登录和连接。" };
}
export function errorText(error: unknown) {
    return typeof error === "object" && error && "message" in error
        ? String(error.message)
        : "操作没有完成，请稍后重试";
}
