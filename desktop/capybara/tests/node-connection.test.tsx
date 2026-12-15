import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from "@testing-library/react";
import App from "../src/App";
import { command } from "../src/bridge";
import { emptyView, type View } from "../src/model";
import { emptyNodes, type NodeView } from "../src/nodes";
import { emptyRouting, type RoutingView } from "../src/routing-model";

vi.mock("../src/bridge", () => ({
    command: vi.fn(),
    preview: null,
    native: false,
    errorText: (error: { message: string }) => error.message,
}));

type SelectionResult = { view: View; nodes: NodeView };
function deferred<T>() {
    let resolve!: (value: T) => void;
    let reject!: (error: Error) => void;
    const promise = new Promise<T>((yes, no) => {
        resolve = yes;
        reject = no;
    });
    return { promise, resolve, reject };
}

let backend: View;
let nodeBackend: NodeView;
let routingBackend: RoutingView;
let select: (args: Record<string, unknown>) => Promise<SelectionResult>;
let snapshots: (() => Promise<View>)[];
const invoke = vi.mocked(command);
const calls = (name: string) =>
    invoke.mock.calls.filter(([commandName]) => commandName === name);
const nodeButton = (name: string) =>
    screen.getByRole<HTMLButtonElement>("button", {
        name: `选择节点 ${name}`,
        exact: true,
    });
const powerButton = () =>
    document.querySelector<HTMLButtonElement>("button.journey-power")!;
function connectedResult(name: string, connectionError: string | null = null) {
    backend = {
        ...backend,
        connection: "connected",
        connection_error: connectionError,
    };
    nodeBackend = {
        ...nodeBackend,
        revision: nodeBackend.revision + 1,
        routes: [{ ...nodeBackend.routes[0], selected: name }],
    };
    return structuredClone({ view: backend, nodes: nodeBackend });
}

beforeEach(() => {
    vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => {} });
    HTMLDialogElement.prototype.showModal = function () {
        this.setAttribute("open", "");
    };
    HTMLDialogElement.prototype.close = function () {
        this.removeAttribute("open");
    };
    backend = {
        ...emptyView,
        logged_in: true,
        platform: "windows",
        profile: { name: "测试用户", email: "test@example.invalid" },
        subscription: {
            status: "active",
            plan_name: "测试套餐",
            expires_at: null,
            traffic: {
                total_bytes: 100 * 1073741824,
                used_bytes: 0,
                remaining_bytes: 100 * 1073741824,
                reset_at: null,
            },
            registered_device_count: 1,
            registered_device_limit: 3,
        },
    };
    nodeBackend = {
        ...emptyNodes,
        revision: 1,
        subscription_synced_at: 1_800_000_000,
        routes: [
            {
                group: "默认连接",
                selected: "日本 01",
                choices: ["日本 01", "美国 02"],
            },
        ],
    };
    routingBackend = {
        ...structuredClone(emptyRouting),
        ready: true,
        targets: ["默认连接", "日本 01", "美国 02"],
    };
    snapshots = [];
    select = async (args) => connectedResult(String(args.name));
    invoke.mockReset().mockImplementation(async (name, args) => {
        if (name === "snapshot") {
            const queued = snapshots.shift();
            return (
                queued ? await queued() : structuredClone(backend)
            ) as never;
        }
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "select_and_connect")
            return (await select(args || {})) as never;
        if (name === "connect" || name === "disconnect") {
            backend = {
                ...backend,
                connection: name === "connect" ? "connected" : "disconnected",
                connection_error: null,
            };
            return structuredClone(backend) as never;
        }
        throw new Error(`Unexpected command: ${name}`);
    });
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

async function mount() {
    await act(async () => {
        render(<App />);
    });
    expect(nodeButton("美国 02").disabled).toBe(false);
    expect(
        screen.getByRole<HTMLButtonElement>("button", {
            name: "全局",
            exact: true,
        }).disabled,
    ).toBe(false);
}

it.each(["美国 02", "日本 01"])(
    "未连接时点击 %s 即连接，当前已选节点也能发起连接",
    async (name) => {
        await mount();
        expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
        fireEvent.click(nodeButton(name));
        await waitFor(() =>
            expect(powerButton().getAttribute("aria-label")).toBe("断开连接"),
        );
        expect(calls("select_and_connect")).toEqual([
            ["select_and_connect", { group: "默认连接", name }],
        ]);
        expect(nodeButton(name).getAttribute("aria-pressed")).toBe("true");
        expect(
            screen.getByText("已连接", { selector: ".connection-state" }),
        ).toBeTruthy();
        expect(calls("select_route")).toHaveLength(0);
        expect(calls("connect")).toHaveLength(0);
        expect(calls("disconnect")).toHaveLength(0);
    },
);

it("已连接切换节点保留连接，主按钮随后仍可明确断开", async () => {
    backend.connection = "connected";
    await mount();
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() =>
        expect(nodeButton("美国 02").getAttribute("aria-pressed")).toBe("true"),
    );
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(calls("select_and_connect")).toHaveLength(1);
    expect(calls("connect")).toHaveLength(0);
    expect(calls("disconnect")).toHaveLength(0);
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("一键连接"),
    );
    expect(calls("disconnect")).toHaveLength(1);
});

it("选择连接失败保持未连接和原节点，显示错误后可重试", async () => {
    select = async () => {
        throw new Error("节点已失效，请重新选择");
    };
    await mount();
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() => expect(nodeButton("美国 02").disabled).toBe(false));
    expect(
        screen.getAllByText("节点已失效，请重新选择").length,
    ).toBeGreaterThan(0);
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
    expect(nodeButton("日本 01").getAttribute("aria-pressed")).toBe("true");
    expect(calls("connect")).toHaveLength(0);
    select = async (args) => connectedResult(String(args.name));
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("断开连接"),
    );
    expect(calls("select_and_connect")).toHaveLength(2);
    expect(screen.queryByText("节点已失效，请重新选择")).toBeNull();
});

it("选择失败后回读真实断开状态和失效套餐，不保留旧的已连接显示", async () => {
    backend.connection = "connected";
    select = async () => {
        backend = {
            ...backend,
            connection: "disconnected",
            subscription: { ...backend.subscription!, status: "expired" },
        };
        nodeBackend = { ...emptyNodes, revision: nodeBackend.revision + 1 };
        throw new Error("套餐已到期，连接已停止");
    };
    await mount();
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("一键连接"),
    );
    expect(powerButton().disabled).toBe(true);
    expect(
        screen.queryByRole("button", { name: "选择节点 日本 01" }),
    ).toBeNull();
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();
});

it("节点连接处理中阻止重复点击、连接按钮、模式和订阅更新", async () => {
    const pending = deferred<SelectionResult>();
    select = () => pending.promise;
    await mount();
    const otherNode = nodeButton("日本 01");
    const power = powerButton();
    const mode = screen.getByRole<HTMLButtonElement>("button", {
        name: "全局",
        exact: true,
    });
    const refresh = screen.getByRole<HTMLButtonElement>("button", {
        name: "更新订阅",
        exact: true,
    });
    // React has not rendered busy yet between these events. The action gate must
    // stop a second selection and the power action synchronously.
    act(() => {
        nodeButton("美国 02").click();
        otherNode.click();
        power.click();
    });
    expect(calls("select_and_connect")).toHaveLength(1);
    expect(calls("connect")).toHaveLength(0);
    expect(calls("disconnect")).toHaveLength(0);
    expect(otherNode.disabled).toBe(true);
    expect(power.disabled).toBe(true);
    expect(mode.disabled).toBe(true);
    expect(refresh.disabled).toBe(true);
    fireEvent.click(mode);
    fireEvent.click(refresh);
    expect(calls("save_routing")).toHaveLength(0);
    expect(calls("refresh_subscription")).toHaveLength(0);
    await act(async () => pending.resolve(connectedResult("美国 02")));
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(powerButton().disabled).toBe(false);
    expect(nodeButton("日本 01").disabled).toBe(false);
});

it("连接前已发出的旧状态响应不能覆盖新的已连接状态", async () => {
    vi.useFakeTimers();
    await mount();
    const old = structuredClone(backend);
    const pending = deferred<View>();
    snapshots.push(() => pending.promise);
    await act(async () => {
        await vi.advanceTimersByTimeAsync(2000);
    });
    expect(snapshots).toHaveLength(0);
    await act(async () => nodeButton("美国 02").click());
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    await act(async () => pending.resolve(old));
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();
});

it("系统代理已开启但检测失败时显示连接待检查，仍提供断开按钮", async () => {
    select = async (args) => connectedResult(String(args.name), "出口检测超时");
    await mount();
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() =>
        expect(
            screen.getByText("连接待检查", { selector: ".connection-state" }),
        ).toBeTruthy(),
    );
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(
        screen.getByRole<HTMLButtonElement>("button", { name: /^连接检测/ })
            .disabled,
    ).toBe(false);
    expect(nodeButton("美国 02").getAttribute("aria-pressed")).toBe("true");
});

it("点击节点后先显示检测中，后台检测结果由状态轮询带回", async () => {
    vi.useFakeTimers();
    select = async (args) => {
        const result = connectedResult(String(args.name));
        backend = { ...backend, connection_checking: true };
        return { ...result, view: structuredClone(backend) };
    };
    await mount();
    await act(async () => nodeButton("美国 02").click());
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(
        screen.getByText("已连接 · 检测中", { selector: ".connection-state" }),
    ).toBeTruthy();
    backend = {
        ...backend,
        connection_checking: false,
        connection_error: "线路暂时无法访问检测站点，可切换线路或重试",
    };
    await act(async () => {
        await vi.advanceTimersByTimeAsync(2000);
    });
    expect(
        screen.getByText("连接待检查", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
});

it("Windows 未提权连接更新 TUN 故障码，诊断摘要与提权重启流程一致", async () => {
    const writeText = vi.fn(async () => {});
    vi.stubGlobal("navigator", {
        ...navigator,
        clipboard: { writeText },
    });
    backend = {
        ...backend,
        platform: "windows",
        capture_mode: "tun",
        tun_elevated: false,
        tun_fault: null,
    };
    const elevateGate = deferred<View>();
    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") return structuredClone(backend) as never;
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "desktop_settings")
            return {
                autostart_enabled: false,
                background_available: true,
            } as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "connect") {
            if (
                backend.capture_mode === "tun" &&
                backend.tun_elevated === false
            ) {
                backend = { ...backend, tun_fault: "elevation_required" };
                throw {
                    code: "TUN_ELEVATION_REQUIRED",
                    message:
                        "本机 TUN 需要管理员权限。请点击“以管理员身份重启”，允许系统授权后再连接。",
                };
            }
            backend = {
                ...backend,
                tun_fault: null,
                connection: "connected",
                connection_error: null,
            };
            return structuredClone(backend) as never;
        }
        if (name === "restart_as_admin") return elevateGate.promise as never;
        if (name === "select_and_connect")
            return (await select(args || {})) as never;
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(screen.getByText("需要管理员权限才能开启本机 TUN")).toBeTruthy();

    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(
            screen.getByText(/本机 TUN 需要管理员权限/, {
                selector: ".inline-error span",
            }),
        ).toBeTruthy(),
    );

    fireEvent.click(screen.getByRole("button", { name: "帮助与设置" }));
    expect(
        screen.getByText(
            /Windows 可直接点击首页“以管理员身份重启”，授权后即可开启。/,
        ),
    ).toBeTruthy();
    await act(async () => {
        fireEvent.click(screen.getByRole("button", { name: "复制诊断摘要" }));
    });
    expect(writeText).toHaveBeenCalledTimes(1);
    const summary = String(writeText.mock.calls[0]?.[0] ?? "");
    expect(summary).toContain("Capture: tun");
    expect(summary).toContain("Elevated: no");
    expect(summary).toContain("TUN fault: elevation_required");
    expect(summary).not.toContain("test@example.invalid");

    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    fireEvent.click(screen.getByRole("button", { name: "以管理员身份重启" }));
    expect(powerButton().getAttribute("aria-label")).toBe("正在请求授权");
    expect(powerButton().disabled).toBe(true);
    expect(
        screen.getByRole<HTMLButtonElement>("button", {
            name: "正在请求授权…",
        }).disabled,
    ).toBe(true);

    backend = { ...backend, tun_elevated: true, tun_fault: null };
    await act(async () => elevateGate.resolve(structuredClone(backend)));
    expect(screen.queryByText("需要管理员权限才能开启本机 TUN")).toBeNull();
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");

    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("断开连接"),
    );
});

it("TUN 连接失败后的慢快照不会覆盖较新的家宽连接或回退显示提权条", async () => {
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    backend = {
        ...backend,
        platform: "windows",
        capture_mode: "tun",
        tun_elevated: false,
        tun_fault: null,
    };
    let staleSnapshot = deferred<View>();
    let holdNextSnapshot: "stale" | "fresh" | null = null;
    let freshSnapshot = deferred<View>();
    let stalePayload!: View;

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") {
            if (holdNextSnapshot === "stale") {
                holdNextSnapshot = null;
                return (await staleSnapshot.promise) as never;
            }
            if (holdNextSnapshot === "fresh") {
                holdNextSnapshot = null;
                return (await freshSnapshot.promise) as never;
            }
            return structuredClone(backend) as never;
        }
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "connect") {
            backend = { ...backend, tun_fault: "elevation_required" };
            stalePayload = structuredClone(backend);
            holdNextSnapshot = "stale";
            throw {
                code: "TUN_ELEVATION_REQUIRED",
                message:
                    "本机 TUN 需要管理员权限。请点击“以管理员身份重启”，允许系统授权后再连接。",
            };
        }
        if (name === "disconnect") {
            backend = {
                ...backend,
                connection: "disconnected",
                proxy_id: null,
                proxy_relay: null,
                proxy_address: null,
                connection_error: null,
            };
            return structuredClone(backend) as never;
        }
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                backend = {
                    ...backend,
                    connection: "connected",
                    connection_error: null,
                    proxy_id: 1,
                    proxy_relay: "香港 01",
                    proxy_address: "216.36.108.173",
                };
                return {} as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(screen.getByText("需要管理员权限才能开启本机 TUN")).toBeTruthy();

    // 1. Trigger TUN connect failure; its post-failure snapshot stays pending.
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(
            screen.getByText(/本机 TUN 需要管理员权限/, {
                selector: ".inline-error span",
            }),
        ).toBeTruthy(),
    );

    // 2. Switch to Residential Proxies and connect proxy #1 while old snapshot is still pending.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );

    // 3. Return to Home, then let the delayed stale snapshot from TUN failure resolve.
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    await act(async () => {
        staleSnapshot.resolve(stalePayload);
    });

    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(screen.getByText("家宽代理使用系统代理")).toBeTruthy();
    expect(screen.queryByText("需要管理员权限才能开启本机 TUN")).toBeNull();
    expect(screen.queryByText(/本机 TUN 需要管理员权限/)).toBeNull();

    // 4. Also verify reverse completion order: stale snapshot finishes (running act finally)
    // while onConnection's fresh snapshot is still in flight.
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("一键连接"),
    );
    staleSnapshot = deferred<View>();
    freshSnapshot = deferred<View>();
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(
            screen.getByText(/本机 TUN 需要管理员权限/, {
                selector: ".inline-error span",
            }),
        ).toBeTruthy(),
    );
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    holdNextSnapshot = "fresh";
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() => expect(holdNextSnapshot).toBeNull());

    await act(async () => {
        staleSnapshot.resolve(stalePayload);
    });
    await act(async () => {
        freshSnapshot.resolve(structuredClone(backend));
    });
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(screen.queryByText("需要管理员权限才能开启本机 TUN")).toBeNull();
});

it("发起家宽 PX-1 连接后切回首页先断开成功，PX-1 迟到返回不会使断开失效且无需等轮询", async () => {
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    backend = {
        ...backend,
        connection: "connected",
        connection_error: null,
    };
    let px1Connect = deferred<Record<string, never>>();
    let disconnectGate: ReturnType<typeof deferred<View>> | null = null;
    let snapshotCount = 0;

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") {
            snapshotCount++;
            return structuredClone(backend) as never;
        }
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "connect") {
            backend = { ...backend, connection: "connected" };
            return structuredClone(backend) as never;
        }
        if (name === "disconnect") {
            if (disconnectGate) return (await disconnectGate.promise) as never;
            backend = {
                ...backend,
                connection: "disconnected",
                proxy_id: null,
                proxy_relay: null,
                proxy_address: null,
                connection_error: null,
            };
            return structuredClone(backend) as never;
        }
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                return (await px1Connect.promise) as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");

    // Case A: Disconnect finishes first, then PX-1 connect resolves late.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));

    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("一键连接"),
    );
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();

    const snapshotsBeforeStalePx1 = snapshotCount;
    // Even if backend snapshot would look connected, stale PX-1 must skip snapshot completely.
    backend = {
        ...backend,
        connection: "connected",
        proxy_id: 1,
        proxy_relay: "香港 01",
        proxy_address: "216.36.108.173",
    };
    await act(async () => {
        px1Connect.resolve({});
    });
    expect(snapshotCount).toBe(snapshotsBeforeStalePx1);
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "家宽代理 PX-1" })).toBeNull();

    // Case B: PX-1 connect resolves while Home disconnect is still in flight;
    // disconnect result must land immediately without waiting for 2s polling.
    backend = {
        ...backend,
        connection: "connected",
        proxy_id: null,
        proxy_relay: null,
        proxy_address: null,
    };
    fireEvent.click(powerButton());
    await waitFor(() =>
        expect(powerButton().getAttribute("aria-label")).toBe("断开连接"),
    );

    px1Connect = deferred<Record<string, never>>();
    disconnectGate = deferred<View>();
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));

    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    fireEvent.click(powerButton());
    expect(powerButton().getAttribute("aria-label")).toBe("正在断开");

    // Stale PX-1 finishes while disconnect RPC is in flight.
    await act(async () => {
        px1Connect.resolve({});
    });
    backend = {
        ...backend,
        connection: "disconnected",
        proxy_id: null,
        proxy_relay: null,
        proxy_address: null,
    };
    await act(async () => {
        disconnectGate!.resolve(structuredClone(backend));
    });
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();
});

it("连续发起 PX-1、PX-2 连接时 PX-2 先完成立刻更新界面，不被挂起或迟到的 PX-1 阻塞或覆盖", async () => {
    const items = [
        {
            id: 1,
            name: "一号家宽",
            address: "216.36.108.173",
            port: 20001,
            status: "active",
            expires_at: 1_900_000_000,
            checked_at: 1_800_000_000,
        },
        {
            id: 2,
            name: "二号家宽",
            address: "198.51.100.88",
            port: 20002,
            status: "active",
            expires_at: 1_900_000_000,
            checked_at: 1_800_000_000,
        },
    ];
    const px1Gate = deferred<Record<string, never>>();
    const px2DisconnectGate = deferred<Record<string, never>>();
    const px2Snapshot = deferred<View>();
    const px1RetrySnapshot = deferred<View>();
    let holdPx2Snapshot = true;
    let holdPx1RetrySnapshot = false;

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") {
            if (holdPx2Snapshot && backend.proxy_id === 2) {
                holdPx2Snapshot = false;
                return (await px2Snapshot.promise) as never;
            }
            if (holdPx1RetrySnapshot && backend.proxy_id === 1) {
                holdPx1RetrySnapshot = false;
                return (await px1RetrySnapshot.promise) as never;
            }
            return structuredClone(backend) as never;
        }
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "residential_request") {
            const action = String(args?.action);
            const payload = (args?.payload || {}) as Record<string, unknown>;
            if (action === "index")
                return {
                    price: 3900,
                    available: 2,
                    items,
                    pending: null,
                } as never;
            if (action === "detail") {
                const found =
                    items.find((p) => p.id === Number(payload.id)) || items[0];
                return {
                    ...found,
                    credentials: {
                        username: `cp_user_${found.id}`,
                        password: "secret",
                    },
                } as never;
            }
            if (action === "disconnect")
                return (await px2DisconnectGate.promise) as never;
            if (action === "connect") {
                if (Number(payload.id) === 1 && !holdPx1RetrySnapshot)
                    return (await px1Gate.promise) as never;
                backend = {
                    ...backend,
                    connection: "connected",
                    connection_error: null,
                    proxy_id: Number(payload.id),
                    proxy_relay:
                        Number(payload.id) === 2 ? "新加坡 01" : "香港 01",
                    proxy_address:
                        Number(payload.id) === 2
                            ? "198.51.100.88"
                            : "216.36.108.173",
                };
                return {} as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();

    // 1. Initiate PX-1 connection (stays pending).
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 一号家宽");
    fireEvent.click(screen.getAllByText("管理 →")[0]);
    await screen.findByText("cp_user_1");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));

    // 2. Navigate away and back to initiate PX-2 connection while PX-1 is still pending.
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 二号家宽");
    fireEvent.click(screen.getAllByText("管理 →")[1]);
    await screen.findByText("cp_user_2");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() => expect(holdPx2Snapshot).toBe(false));

    // 3. PX-2 snapshot resolves while PX-1 is STILL hung -> UI updates immediately to PX-2.
    const px2View = structuredClone(backend);
    await act(async () => {
        px2Snapshot.resolve(px2View);
    });
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );

    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-2" })).toBeTruthy();
    expect(screen.getByText("新加坡 01 → 198.51.100.88")).toBeTruthy();
    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();

    // 4. Stale PX-1 finally resolves late -> must not overwrite PX-2 even if backend were mutated.
    backend = {
        ...backend,
        proxy_id: 1,
        proxy_relay: "香港 01",
        proxy_address: "216.36.108.173",
    };
    await act(async () => {
        px1Gate.resolve({});
    });
    expect(screen.getByRole("heading", { name: "家宽代理 PX-2" })).toBeTruthy();
    expect(screen.getByText("新加坡 01 → 198.51.100.88")).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "家宽代理 PX-1" })).toBeNull();

    // 5. Reverse mid-flight interleaving: an older residential request finishes WHILE a newer
    // residential connect's snapshot is still in flight -> newer snapshot still lands immediately.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 二号家宽");
    fireEvent.click(screen.getAllByText("管理 →")[1]);
    await screen.findByText("cp_user_2");
    fireEvent.click(screen.getByRole("button", { name: "断开代理" }));

    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 一号家宽");
    fireEvent.click(screen.getAllByText("管理 →")[0]);
    await screen.findByText("cp_user_1");
    holdPx1RetrySnapshot = true;
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() => expect(backend.proxy_id).toBe(1));
    const px1View = structuredClone(backend);

    // Older PX-2 disconnect resolves while PX-1's post-connect snapshot is still in flight.
    await act(async () => {
        px2DisconnectGate.resolve({});
    });
    await act(async () => {
        px1RetrySnapshot.resolve(px1View);
    });
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(screen.getByText("香港 01 → 216.36.108.173")).toBeTruthy();
});

it("首页 selectNode 发起后切去家宽连接 PX-1 成功，旧 selectNode 迟到报 TUN 权限错不污染首页", async () => {
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    backend = {
        ...backend,
        platform: "windows",
        capture_mode: "tun",
        tun_elevated: false,
        tun_fault: null,
        connection: "disconnected",
    };
    const selectGate = deferred<SelectionResult>();
    select = () => selectGate.promise;

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") return structuredClone(backend) as never;
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "select_and_connect")
            return (await select(args || {})) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                backend = {
                    ...backend,
                    connection: "connected",
                    connection_error: null,
                    proxy_id: 1,
                    proxy_relay: "香港 01",
                    proxy_address: "216.36.108.173",
                };
                return {} as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(screen.getByText("需要管理员权限才能开启本机 TUN")).toBeTruthy();

    // 1. Click a node on Home to start selectNode (stays pending).
    fireEvent.click(nodeButton("美国 02"));
    expect(calls("select_and_connect")).toHaveLength(1);

    // 2. Switch to Residential Proxies and connect PX-1 while selectNode is in flight.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );

    // 3. Stale selectNode rejects late with TUN_ELEVATION_REQUIRED.
    await act(async () => {
        selectGate.reject(
            new Error(
                "本机 TUN 需要管理员权限。请点击“以管理员身份重启”，允许系统授权后再连接。",
            ),
        );
    });

    // 4. Return to Home: PX-1 remains connected and no TUN elevation error or alert appears.
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(powerButton().disabled).toBe(false);
    expect(screen.getByText("家宽代理使用系统代理")).toBeTruthy();
    expect(screen.queryByText("需要管理员权限才能开启本机 TUN")).toBeNull();
    expect(screen.queryByText(/本机 TUN 需要管理员权限/)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
});

it("首页 selectNode 未返回时切去家宽连上 PX-1，切回首页立即释放占位并可正常断开", async () => {
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    backend = {
        ...backend,
        connection: "connected",
        connection_error: null,
    };
    const selectGate = deferred<SelectionResult>();
    const disconnectGate = deferred<View>();
    select = () => selectGate.promise;

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") return structuredClone(backend) as never;
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "select_and_connect")
            return (await select(args || {})) as never;
        if (name === "disconnect")
            return (await disconnectGate.promise) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                backend = {
                    ...backend,
                    connection: "connected",
                    connection_error: null,
                    proxy_id: 1,
                    proxy_relay: "香港 01",
                    proxy_address: "216.36.108.173",
                };
                return {} as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");

    // 1. Start selectNode on Home and keep it pending.
    fireEvent.click(nodeButton("美国 02"));
    expect(calls("select_and_connect")).toHaveLength(1);
    expect(powerButton().getAttribute("aria-label")).toBe("正在切换节点");
    expect(powerButton().disabled).toBe(true);
    expect(screen.getByText("正在切换 美国 02…")).toBeTruthy();

    // 2. Switch to Residential Proxies and connect PX-1 while selectNode is still in flight.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );

    // 3. Return to Home while old selectNode is STILL pending: busy and nodes.pending must already be released.
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");
    expect(powerButton().disabled).toBe(false);
    expect(nodeButton("美国 02").disabled).toBe(false);
    expect(screen.queryByText("正在切换 美国 02…")).toBeNull();

    // 4. Click disconnect on Home; while disconnect is in flight, let stale selectNode finish.
    fireEvent.click(powerButton());
    expect(calls("disconnect")).toHaveLength(1);
    expect(powerButton().getAttribute("aria-label")).toBe("正在断开");
    expect(powerButton().disabled).toBe(true);

    await act(async () => {
        selectGate.resolve({
            view: {
                ...backend,
                connection: "connected",
                proxy_id: null,
                proxy_relay: null,
                proxy_address: null,
            },
            nodes: {
                ...nodeBackend,
                revision: nodeBackend.revision + 1,
                routes: [{ ...nodeBackend.routes[0], selected: "美国 02" }],
            },
        });
    });

    // Stale selectNode finally must NOT clear the active disconnect busy/acting state.
    expect(powerButton().getAttribute("aria-label")).toBe("正在断开");
    expect(powerButton().disabled).toBe(true);

    // 5. Disconnect finishes and cleanly lands disconnected state.
    backend = {
        ...backend,
        connection: "disconnected",
        proxy_id: null,
        proxy_relay: null,
        proxy_address: null,
        connection_error: null,
    };
    await act(async () => {
        disconnectGate.resolve(structuredClone(backend));
    });
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
    expect(powerButton().disabled).toBe(false);
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "家宽代理 PX-1" })).toBeNull();
});

it("selectNode 失败触发 nodes.refresh 期间家宽连接成功，迟到的 nodes_snapshot 失败不写入旧节点错误", async () => {
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    const staleRefreshGate = deferred<NodeView>();
    let holdNodesRefresh = false;
    let heldRefreshEntered = false;
    select = async () => {
        holdNodesRefresh = true;
        throw new Error("节点连接失败");
    };

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") return structuredClone(backend) as never;
        if (name === "nodes_snapshot") {
            if (holdNodesRefresh) {
                holdNodesRefresh = false;
                heldRefreshEntered = true;
                return (await staleRefreshGate.promise) as never;
            }
            return structuredClone(nodeBackend) as never;
        }
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "select_and_connect")
            return (await select(args || {})) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                backend = {
                    ...backend,
                    connection: "connected",
                    connection_error: null,
                    proxy_id: 1,
                    proxy_relay: "香港 01",
                    proxy_address: "216.36.108.173",
                };
                return {} as never;
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();

    // 1. Trigger selectNode failure so it enters nodes.refresh() and hangs there.
    fireEvent.click(nodeButton("美国 02"));
    await waitFor(() => expect(heldRefreshEntered).toBe(true));

    // 2. Connect Residential Proxy PX-1 while stale nodes.refresh() is still in flight.
    fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    await screen.findByText("🇺🇸 工作家宽");
    fireEvent.click(screen.getByText("管理 →"));
    await screen.findByText("cp_user");
    fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    await waitFor(() =>
        expect(screen.getByRole("button", { name: "断开代理" })).toBeTruthy(),
    );

    // 3. Stale nodes_snapshot rejects late.
    await act(async () => {
        staleRefreshGate.reject(new Error("旧节点快照刷新失败"));
    });

    // 4. Return to Home: no stale node error appears.
    fireEvent.click(screen.getByRole("button", { name: "首页" }));
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(screen.queryByText("旧节点快照刷新失败")).toBeNull();
    expect(screen.queryByText("节点连接失败")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
});

it("已连接状态下切换家宽失败时立刻对账 snapshot，切回首页立即看到未连接而无需等 2 秒轮询", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
    const proxyItem = {
        id: 1,
        name: "工作家宽",
        address: "216.36.108.173",
        port: 20001,
        status: "active",
        expires_at: 1_900_000_000,
        checked_at: 1_800_000_000,
    };
    backend = {
        ...backend,
        connection: "connected",
        connection_error: null,
    };

    invoke.mockImplementation(async (name, args) => {
        if (name === "snapshot") return structuredClone(backend) as never;
        if (name === "nodes_snapshot")
            return structuredClone(nodeBackend) as never;
        if (name === "routing_snapshot")
            return structuredClone(routingBackend) as never;
        if (name === "store_request" || name === "fetch_notices")
            return (
                name === "fetch_notices"
                    ? { items: [], total: 0, page: 1, page_size: 10 }
                    : []
            ) as never;
        if (name === "update_snapshot")
            return {
                phase: "current",
                last_checked: 1_800_000_000,
                release: null,
                prompt: false,
                downloaded: 0,
                total: null,
                error: null,
                manual_install: false,
            } as never;
        if (name === "residential_request") {
            const action = String(args?.action);
            if (action === "index")
                return {
                    price: 3900,
                    available: 1,
                    items: [proxyItem],
                    pending: null,
                } as never;
            if (action === "detail")
                return {
                    ...proxyItem,
                    credentials: { username: "cp_user", password: "secret" },
                } as never;
            if (action === "connect") {
                // Native residential_request("connect") closes old core before exit check fails.
                backend = {
                    ...backend,
                    connection: "disconnected",
                    proxy_id: null,
                    proxy_relay: null,
                    proxy_address: null,
                    connection_error: null,
                };
                throw new Error("家宽出口检测失败");
            }
        }
        throw new Error(`Unexpected command: ${name}`);
    });

    await mount();
    expect(
        screen.getByText("已连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("断开连接");

    await act(async () => {
        fireEvent.click(screen.getByRole("button", { name: "家宽代理" }));
    });
    expect(screen.getByText("🇺🇸 工作家宽")).toBeTruthy();
    await act(async () => {
        fireEvent.click(screen.getByText("管理 →"));
    });
    expect(screen.getByText("cp_user")).toBeTruthy();

    const snapshotsBeforeFail = calls("snapshot").length;
    await act(async () => {
        fireEvent.click(screen.getByRole("button", { name: "连接此代理" }));
    });
    expect(screen.getByRole("alert").textContent).toBe("家宽出口检测失败");
    expect(calls("snapshot").length).toBe(snapshotsBeforeFail + 1);

    // Without advancing the 2-second polling timer, Home already reflects disconnected state.
    await act(async () => {
        fireEvent.click(screen.getByRole("button", { name: "首页" }));
    });
    expect(
        screen.getByText("未连接", { selector: ".connection-state" }),
    ).toBeTruthy();
    expect(powerButton().getAttribute("aria-label")).toBe("一键连接");
});
