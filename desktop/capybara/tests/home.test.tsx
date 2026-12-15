import { afterEach, expect, it, vi } from "vitest";
import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from "@testing-library/react";
import Home, { nodeLocation } from "../src/Home";
import { emptyView, type View } from "../src/model";
import { emptyNodes } from "../src/nodes";

afterEach(cleanup);
function setup(overrides: Partial<View> = {}) {
    const view: View = {
        ...emptyView,
        logged_in: true,
        connection: "connected",
        ...overrides,
    };
    const nodes = {
        view: {
            ...emptyNodes,
            routes: [
                {
                    group: "默认连接",
                    selected: "新加坡 01",
                    choices: ["新加坡 01", "日本 02", "美国 03", "自动选择"],
                },
                {
                    group: "影音分流",
                    selected: "日本影音",
                    choices: ["日本影音", "香港影音"],
                },
            ],
        },
        pending: null,
        error: "",
        ready: true,
        subscriptionPending: null,
        subscriptionError: "",
        subscriptionMessage: "",
        refreshSubscription: vi.fn(async () => {}),
        setSubscriptionInterval: vi.fn(async () => {}),
        select: vi.fn(async () => {}),
        test: vi.fn(async () => {}),
    };
    const onAction = vi.fn(async () => {}),
        onPrimary = vi.fn();
    const props = {
        view,
        nodes,
        busy: "",
        eligible: true,
        primaryText: "断开连接",
        onPrimary,
        onAction,
        onPlans: vi.fn(),
        notice: null,
    };
    const result = render(<Home {...props} />);
    return { ...result, props, onAction, onPrimary };
}
it("搜索和地区筛选保留真实名称，切换始终提交对应分流组", () => {
    const { props } = setup();
    const panel = within(screen.getByRole("region", { name: "首页节点列表" }));
    fireEvent.click(panel.getByRole("button", { name: "亚洲", exact: true }));
    expect(
        panel.queryByRole("button", { name: "选择节点 美国 03" }),
    ).toBeNull();
    fireEvent.change(panel.getByRole("textbox", { name: "搜索节点" }), {
        target: { value: "日本" },
    });
    fireEvent.click(panel.getByRole("button", { name: "选择节点 日本 02" }));
    expect(props.nodes.select).toHaveBeenLastCalledWith("默认连接", "日本 02");
    fireEvent.change(panel.getByRole("combobox", { name: "选择分流组" }), {
        target: { value: "影音分流" },
    });
    expect(
        (panel.getByRole("textbox", { name: "搜索节点" }) as HTMLInputElement)
            .value,
    ).toBe("");
    fireEvent.click(panel.getByRole("button", { name: "选择节点 香港影音" }));
    expect(props.nodes.select).toHaveBeenLastCalledWith("影音分流", "香港影音");
});
it("登录后未连接即可选节点和测速，断开保留节点，注销不展示旧节点", () => {
    const { props, rerender } = setup({ connection: "disconnected" });
    fireEvent.click(screen.getByRole("button", { name: "选择节点 日本 02" }));
    expect(props.nodes.select).toHaveBeenCalledWith("默认连接", "日本 02");
    fireEvent.click(screen.getByRole("button", { name: "一键测速" }));
    expect(props.nodes.test).toHaveBeenCalledTimes(1);
    rerender(
        <Home {...props} view={{ ...props.view, connection: "connected" }} />,
    );
    rerender(<Home {...props} />);
    expect(
        screen.getByRole("button", { name: "选择节点 新加坡 01" }),
    ).toBeTruthy();
    rerender(<Home {...props} view={{ ...props.view, logged_in: false }} />);
    expect(
        screen.queryByRole("button", { name: "选择节点 新加坡 01" }),
    ).toBeNull();
});
it("切换立即提示处理中，确认前保留当前节点；延迟逐项显示", () => {
    const { props, rerender } = setup();
    rerender(
        <Home
            {...props}
            nodes={{
                ...props.nodes,
                pending: { group: "默认连接", name: "日本 02" },
                view: {
                    ...props.nodes.view,
                    testing: true,
                    entries: { "日本 02": { status: "ok", ms: 18 } },
                    delays: {
                        "新加坡 01": { status: "slow", ms: 6200 },
                        "日本 02": { status: "pending", ms: null },
                        "美国 03": { status: "本次不可达", ms: null },
                    },
                },
            }}
        />,
    );
    expect(screen.getByLabelText("正在切换")).toBeTruthy();
    expect(
        screen
            .getByRole("button", { name: "选择节点 新加坡 01" })
            .getAttribute("aria-pressed"),
    ).toBe("true");
    expect(
        screen
            .getByRole("button", { name: "选择节点 日本 02" })
            .getAttribute("aria-pressed"),
    ).toBe("false");
    expect(screen.getByText("联网 响应慢 · 6200 ms")).toBeTruthy();
    expect(screen.getByText("入口 18 ms")).toBeTruthy();
    expect(screen.getByText("联网 测速中")).toBeTruthy();
    expect(screen.getByText("联网 本次不可达")).toBeTruthy();
    expect(
        screen
            .getByRole("button", { name: "测速中 2/3" })
            .hasAttribute("disabled"),
    ).toBe(true);
});
it("资格不可用或正在处理时不能连接与重复切换", () => {
    const { props, rerender, onPrimary, onAction } = setup();
    rerender(<Home {...props} eligible={false} busy="select_route" />);
    fireEvent.click(
        screen.getByRole("button", { name: "断开连接", exact: true }),
    );
    fireEvent.click(screen.getByRole("button", { name: "选择节点 日本 02" }));
    expect(onPrimary).not.toHaveBeenCalled();
    expect(onAction).not.toHaveBeenCalled();
});
it("连接异常不显示成功状态，未测延迟和速度不伪造", () => {
    setup({ connection_error: "连接检测失败" });
    expect(screen.getByText("连接待检查")).toBeTruthy();
    expect(screen.queryByText("已连接", { exact: true })).toBeNull();
    expect(document.body.textContent).not.toMatch(/\d+\s*(ms|Mbps)/);
    expect(nodeLocation("未命名节点")).toEqual({ flag: "", region: "其他" });
});
it("开启代理后立即显示已连接，后台检测结果到达后再更新", () => {
    const { props, rerender } = setup({ connection_checking: true });
    expect(screen.getByText("已连接 · 检测中")).toBeTruthy();
    expect(screen.getByText("正在检测线路…")).toBeTruthy();
    const check = screen.getByRole("button", { name: /正在检测/ });
    expect((check as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByRole("button", { name: "断开连接" })).toBeTruthy();

    rerender(
        <Home
            {...props}
            view={{ ...props.view, connection_checking: false }}
        />,
    );
    expect(screen.getByText("已连接", { exact: true })).toBeTruthy();
    expect(
        (
            screen.getByRole("button", {
                name: /连接检测/,
            }) as HTMLButtonElement
        ).disabled,
    ).toBe(false);

    rerender(
        <Home
            {...props}
            view={{
                ...props.view,
                connection_checking: false,
                connection_error: "线路暂时无法访问检测站点，可切换线路或重试",
            }}
        />,
    );
    expect(screen.getByText("连接待检查")).toBeTruthy();
    expect(screen.queryByText("已连接 · 检测中")).toBeNull();
});
it("更新订阅入口独立于流量刷新，空列表仍能更新且显示真实配置时间", () => {
    const { props, rerender, onAction } = setup({
        synced_at: 1_800_000_000,
        subscription: {
            status: "active",
            plan_name: "测试",
            expires_at: null,
            traffic: {
                total_bytes: 100,
                used_bytes: 0,
                remaining_bytes: 100,
                reset_at: null,
            },
            registered_device_count: 1,
            registered_device_limit: 3,
        },
    });
    rerender(
        <Home
            {...props}
            nodes={{ ...props.nodes, view: { ...emptyNodes, revision: 3 } }}
        />,
    );
    expect(screen.getByText("每 1 小时 自动更新")).toBeTruthy();
    expect(screen.getByText("上次更新：尚未更新")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "更新订阅" }));
    expect(props.nodes.refreshSubscription).toHaveBeenCalledTimes(1);
    expect(onAction).not.toHaveBeenCalled();
    expect(screen.queryByText(/线路已恢复|节点可用/)).toBeNull();
});
it("未登录、套餐不可用、更新或切换处理中不能触发订阅更新", () => {
    const { props, rerender } = setup({ logged_in: false });
    fireEvent.click(screen.getByRole("button", { name: "更新订阅" }));
    expect(props.nodes.refreshSubscription).not.toHaveBeenCalled();
    rerender(<Home {...props} view={{ ...props.view, logged_in: true }} />);
    expect(
        screen
            .getByRole("button", { name: "更新订阅" })
            .hasAttribute("disabled"),
    ).toBe(true);
    rerender(
        <Home
            {...props}
            view={{ ...props.view, logged_in: true }}
            nodes={{
                ...props.nodes,
                view: { ...props.nodes.view, loading: true },
            }}
        />,
    );
    expect(
        screen.getByRole("button", { name: "更新中" }).hasAttribute("disabled"),
    ).toBe(true);
    expect(
        screen
            .getByRole("button", { name: "选择节点 日本 02" })
            .hasAttribute("disabled"),
    ).toBe(true);
});
it("配置刷新失败保留成功时间和测速错误，不显示连接恢复", () => {
    const { props, rerender } = setup({ connection_error: "连接检测失败" });
    const updated = 1_700_000_000;
    rerender(
        <Home
            {...props}
            nodes={{
                ...props.nodes,
                subscriptionError: "订阅更新失败",
                view: {
                    ...props.nodes.view,
                    subscription_synced_at: updated,
                    error: "订阅更新失败",
                    delays: {
                        "新加坡 01": { status: "超时（12 秒）", ms: null },
                    },
                },
            }}
        />,
    );
    expect(screen.getByRole("alert").textContent).toBe("订阅更新失败");
    expect(screen.getByText(/上次更新：/).textContent).not.toContain(
        "尚未更新",
    );
    expect(screen.getByText("连接待检查")).toBeTruthy();
    expect(screen.getByText("联网 超时（12 秒）")).toBeTruthy();
    rerender(
        <Home
            {...props}
            nodes={{ ...props.nodes, subscriptionMessage: "订阅已更新" }}
        />,
    );
    expect(screen.getByText("订阅已更新")).toBeTruthy();
    expect(screen.getByText("连接待检查")).toBeTruthy();
});

it("家宽连接显示已购出口和中转线路并支持从首页复检", () => {
    const { onAction, props, rerender } = setup({
        proxy_id: 1,
        proxy_relay: "香港测试",
        proxy_address: "192.0.2.1",
    });
    expect(screen.getByRole("heading", { name: "家宽代理 PX-1" })).toBeTruthy();
    expect(screen.getByText("香港测试 → 192.0.2.1")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /连接检测/ }));
    expect(onAction).toHaveBeenCalledWith("check_connection");
    rerender(
        <Home
            {...props}
            view={{ ...props.view, connection_error: "出口检测超时" }}
        />,
    );
    expect(screen.getByText("连接待检查")).toBeTruthy();
    expect(screen.getByText("出口检测超时")).toBeTruthy();
});

it("断开时可选择本机 TUN，连接期间锁定接管方式，家宽显示实际系统代理", () => {
    const { props, onAction, rerender } = setup({ connection: "disconnected" });
    const tun = () =>
        screen.getByRole("button", { name: "本机 TUN" }) as HTMLButtonElement;
    fireEvent.click(tun());
    expect(onAction).toHaveBeenCalledWith("set_capture_mode", { mode: "tun" });
    rerender(
        <Home
            {...props}
            view={{
                ...props.view,
                capture_mode: "tun",
                connection: "connected",
            }}
        />,
    );
    expect(tun().getAttribute("aria-pressed")).toBe("true");
    expect(tun().disabled).toBe(true);
    expect(screen.getByText("本机 TUN 已开启")).toBeTruthy();
    rerender(
        <Home
            {...props}
            view={{
                ...props.view,
                capture_mode: "tun",
                connection: "connected",
                proxy_id: 12,
            }}
        />,
    );
    expect(tun().getAttribute("aria-pressed")).toBe("false");
    expect(screen.getByText("家宽代理使用系统代理")).toBeTruthy();
});

it("Windows 未提权选择本机 TUN 时展示紧凑提权条，其余场景隐藏", () => {
    const { props, onAction, rerender } = setup({
        platform: "windows",
        connection: "disconnected",
        capture_mode: "tun",
        tun_elevated: false,
    });
    expect(screen.getByText("需要管理员权限才能开启本机 TUN")).toBeTruthy();
    expect(
        document
            .querySelector(".home-center")
            ?.classList.contains("has-elevation"),
    ).toBe(true);
    const elevate = screen.getByRole("button", {
        name: "以管理员身份重启",
    }) as HTMLButtonElement;
    expect(elevate.disabled).toBe(false);
    fireEvent.click(elevate);
    expect(onAction).toHaveBeenCalledWith("restart_as_admin");

    rerender(<Home {...props} busy="restart_as_admin" />);
    const pendingElevate = screen.getByRole("button", {
        name: "正在请求授权…",
    }) as HTMLButtonElement;
    expect(pendingElevate.disabled).toBe(true);

    for (const override of [
        { tun_elevated: true },
        { capture_mode: "system" as const },
        { tun_elevated: null },
        { connection: "connected" as const },
        { proxy_id: 9 },
    ]) {
        rerender(<Home {...props} view={{ ...props.view, ...override }} />);
        expect(screen.queryByText("需要管理员权限才能开启本机 TUN")).toBeNull();
        expect(
            screen.queryByRole("button", { name: "以管理员身份重启" }),
        ).toBeNull();
        expect(
            document
                .querySelector(".home-center")
                ?.classList.contains("has-elevation"),
        ).toBe(false);
    }
});
