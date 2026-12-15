#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod account;
mod credentials;
mod desktop;
mod engine;
mod invite;
mod nodes;
mod notices;
mod proxy;
mod residential;
mod residential_bridge;
mod routing;
mod subscription;
mod tun;
mod updates;
use account::{Account, BrowserSession, Fault};
use serde::Serialize;
use serde_json::Value;
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{Manager, State};
use tokio::sync::Mutex;
use tun::{CaptureMode, TunFaultKind};

pub fn private_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let temporary = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary).map_err(|_| "无法写入应用数据")?;
    file.write_all(content).map_err(|_| "应用数据写入失败")?;
    file.sync_all().map_err(|_| "应用数据保存失败")?;
    drop(file);
    // Windows rename cannot replace an existing file. The temp file remains private.
    #[cfg(windows)]
    if path.exists() {
        std::fs::remove_file(path).map_err(|_| "无法替换应用数据")?;
    }
    std::fs::rename(temporary, path).map_err(|_| "无法保存应用数据".into())
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Clone, Serialize)]
struct BrowserView {
    registration: bool,
    phase: String,
    expires_at: Option<u64>,
    error: Option<String>,
}
#[derive(Clone, Serialize)]
struct View {
    logged_in: bool,
    session_needs_unlock: bool,
    browser_login: Option<BrowserView>,
    profile: Option<Value>,
    subscription: Option<Value>,
    synced_at: Option<u64>,
    sync_error: Option<String>,
    sync_error_code: Option<String>,
    capture_mode: CaptureMode,
    tun_elevated: Option<bool>,
    tun_fault: Option<TunFaultKind>,
    connection: String,
    connection_error: Option<String>,
    connection_checking: bool,
    proxy_id: Option<u64>,
    proxy_relay: Option<String>,
    proxy_address: Option<String>,
    version: String,
    platform: String,
}
impl Default for View {
    fn default() -> Self {
        Self {
            logged_in: false,
            session_needs_unlock: false,
            browser_login: None,
            profile: None,
            subscription: None,
            synced_at: None,
            sync_error: None,
            sync_error_code: None,
            capture_mode: CaptureMode::System,
            tun_elevated: tun::is_elevated(),
            tun_fault: None,
            connection: "disconnected".into(),
            connection_error: None,
            connection_checking: false,
            proxy_id: None,
            proxy_relay: None,
            proxy_address: None,
            version: account::VERSION.into(),
            platform: account::platform().into(),
        }
    }
}
impl View {
    fn check_tun_permission(&mut self, elevated: Option<bool>) -> Result<(), Fault> {
        self.tun_elevated = elevated;
        if self.capture_mode == CaptureMode::Tun && elevated == Some(false) {
            self.tun_fault = Some(TunFaultKind::ElevationRequired);
            return Err(TunFaultKind::ElevationRequired.fault());
        }
        Ok(())
    }
    fn set_sync_error(&mut self, error: Option<&Fault>) {
        if error.is_some_and(|e| e.code == "SUBSCRIPTION_UNAVAILABLE") {
            self.subscription = None;
            self.synced_at = None;
        }
        self.sync_error = error.map(|e| e.message.clone());
        self.sync_error_code = error.map(|e| e.code.clone());
    }
}
#[derive(Serialize)]
struct SelectConnectionView {
    view: View,
    nodes: nodes::NodeView,
}

// Keep connection state tied to successful proxy activation. The external probe runs afterwards
// so the button reflects the local switch at once. Returns whether a new probe is needed.
fn activate_connection<E>(view: &mut View, enable: E) -> Result<bool, Fault>
where
    E: FnOnce() -> Result<(), String>,
{
    if view.connection == "connected" {
        return Ok(false);
    }
    enable()?;
    view.tun_fault = None;
    view.connection = "connected".into();
    view.connection_error = None;
    view.connection_checking = true;
    Ok(true)
}

#[derive(Default)]
struct ConnectionChecks {
    generation: u64,
    route: Option<u64>,
}
impl ConnectionChecks {
    fn begin(&mut self, view: &mut View, route: Option<u64>) -> u64 {
        self.generation += 1;
        self.route = route;
        view.connection_checking = true;
        self.generation
    }

    fn reset(&mut self, view: &mut View) {
        self.generation += 1;
        self.route = None;
        view.connection_checking = false;
        view.connection_error = None;
    }

    fn reconcile_route(&mut self, view: &mut View, revision: u64) {
        if self.route.is_some_and(|route| route != revision) {
            self.reset(view);
        }
    }
}

struct PendingCheck {
    tun: bool,
    control: engine::Controller,
    generation: u64,
}

// A probe result only applies to the connection that started it; a disconnect, reconnect or
// manual check advances the generation and makes older results stale.
fn finish_check(
    view: &mut View,
    current_generation: u64,
    pending_generation: u64,
    same_controller: bool,
    result: Result<(), String>,
) {
    if current_generation != pending_generation
        || !same_controller
        || view.connection != "connected"
    {
        return;
    }
    view.connection_error = result.err();
    view.connection_checking = false;
}

fn spawn_connection_check(state: Arc<Mutex<Runtime>>, pending: PendingCheck) {
    tauri::async_runtime::spawn(async move {
        let result = pending.control.check_path(pending.tun).await;
        state.lock().await.complete_check(pending, result).await;
    });
}

// The background loop refreshes the subscription every 30 seconds; a recent active result lets a
// connection skip another account round trip. Node servers still enforce access independently.
fn subscription_fresh(view: &View, nodes_ready: bool, now: u64) -> bool {
    nodes_ready
        && view.sync_error.is_none()
        && view
            .synced_at
            .is_some_and(|synced| now >= synced && now - synced <= 60)
        && view.subscription.as_ref().is_some_and(|s| {
            s["status"] == "active"
                && match s.get("expires_at") {
                    Some(Value::Null) => true, // A perpetual subscription.
                    Some(Value::String(expires)) => chrono::DateTime::parse_from_rfc3339(expires)
                        .ok()
                        .and_then(|date| u64::try_from(date.timestamp()).ok())
                        .is_some_and(|expiry| expiry > now),
                    _ => false,
                }
        })
}

struct Runtime {
    proxy_engine: Option<engine::Engine>,
    proxy_bridge: Option<residential_bridge::Bridge>,
    proxy_expires: u64,
    proxy_revision: u64,
    account: Account,
    browser_attempt: Option<String>,
    browser_session: Option<BrowserSession>,
    nodes: Arc<Mutex<nodes::Nodes>>,
    dir: PathBuf,
    binary: PathBuf,
    view: View,
    app: tauri::AppHandle,
    installing: Arc<std::sync::atomic::AtomicBool>,
    exiting: Arc<AtomicU8>,
    checks: ConnectionChecks,
}
impl Runtime {
    fn ensure_not_exiting(&self) -> Result<(), Fault> {
        if self.exiting.load(Ordering::SeqCst) != 0 {
            return Err(Fault::local("应用正在退出，请稍候"));
        }
        Ok(())
    }

    fn cancel_browser_attempt(&mut self) {
        self.browser_attempt = None;
        self.view.browser_login = None;
        if let Some(session) = self.browser_session.take() {
            tauri::async_runtime::spawn(async move {
                session.cancel().await;
            });
        }
    }
    async fn connect_to(
        &mut self,
        target: Option<(String, String)>,
    ) -> Result<(nodes::NodeView, Option<PendingCheck>), Fault> {
        self.ensure_not_exiting()?;
        if self.installing.load(Ordering::SeqCst) {
            return Err(Fault::local("正在更新，请稍候再连接"));
        }
        self.view.check_tun_permission(tun::is_elevated())?;
        if self.proxy_engine.is_some() {
            self.shutdown().await?;
        }
        self.check_process().await;
        if self.view.connection != "connected" {
            let nodes_ready = self.nodes.lock().await.engine.is_some();
            // Refresh eligibility before selecting unless a recent result is still valid: the
            // refresh can replace the node list.
            if !(self.account.logged_in() && subscription_fresh(&self.view, nodes_ready, now())) {
                self.sync().await?;
            }
            if !self.view.logged_in
                || self
                    .view
                    .subscription
                    .as_ref()
                    .is_none_or(|s| s["status"] != "active")
            {
                return Err(Fault::local("当前套餐不可用，请查看首页提示"));
            }
        }
        let shared = self.nodes.clone();
        let mut nodes = shared.lock().await;
        if let Some((group, name)) = target {
            if let Err(error) = nodes.select_route(group, name).await {
                drop(nodes);
                // A failed selection can stop the core when rollback fails. Reconcile the
                // connection immediately through the existing proxy recovery path.
                self.check_process().await;
                return Err(error);
            }
        }
        let tun = self.view.capture_mode == CaptureMode::Tun;
        if tun && self.view.connection != "connected" {
            nodes.set_tun(true).await.inspect_err(|error| {
                self.view.tun_fault =
                    TunFaultKind::from_fault_code(&error.code).or(Some(TunFaultKind::ListenFailed));
            })?;
        }
        let control = std::ops::Deref::deref(
            nodes
                .engine
                .as_ref()
                .ok_or_else(|| Fault::local("节点尚未准备好，请稍后重试"))?,
        )
        .clone();
        self.checks
            .reconcile_route(&mut self.view, nodes.route_revision);
        let activated = activate_connection(&mut self.view, || {
            if tun {
                Ok(())
            } else {
                proxy::enable(&self.dir, control.port)
            }
        })?;
        let pending = activated.then(|| PendingCheck {
            tun,
            control,
            generation: self
                .checks
                .begin(&mut self.view, Some(nodes.route_revision)),
        });
        Ok((nodes.view.clone(), pending))
    }

    async fn sync(&mut self) -> Result<(), Fault> {
        if let Some(id) = self.view.proxy_id {
            match self
                .account
                .get(&format!("client/proxies/detail?id={id}"))
                .await
            {
                Ok(data) => {
                    if data["status"] != "active"
                        || data["revision"].as_u64() != Some(self.proxy_revision)
                    {
                        self.shutdown().await?;
                    } else {
                        self.proxy_expires = data["expires_at"].as_u64().unwrap_or(0);
                    }
                }
                Err(error)
                    if subscription::invalidates_session(&error) || !self.account.logged_in() =>
                {
                    self.shutdown().await?;
                }
                Err(_) => {}
            }
        }
        self.sync_subscription(false).await
    }
    async fn sync_subscription(&mut self, force_config: bool) -> Result<(), Fault> {
        self.view.logged_in = self.account.logged_in();
        if !self.account.logged_in() {
            return if force_config {
                Err(Fault::local("请先登录账号"))
            } else {
                Ok(())
            };
        }
        let result = self.account.get("user/subscription").await;
        match result {
            Ok(subscription) => {
                let active = subscription["status"] == "active";
                let previous_active = self
                    .view
                    .subscription
                    .as_ref()
                    .is_some_and(|s| s["status"] == "active");
                if previous_active && !active && self.proxy_engine.is_none() {
                    use tauri_plugin_notification::NotificationExt;
                    let message = match subscription["status"].as_str() {
                        Some("traffic_exhausted") => {
                            "本期流量已用完，连接已暂停。打开卡皮巴拉查看重置时间或续费。"
                        }
                        Some("expired") => "套餐已到期，连接已暂停。续费后即可重新连接。",
                        _ => "套餐状态发生变化，请打开卡皮巴拉查看。",
                    };
                    let _ = self
                        .app
                        .notification()
                        .builder()
                        .title("卡皮巴拉 · 套餐提醒")
                        .body(message)
                        .show();
                }
                self.view.subscription = Some(subscription);
                self.view.synced_at = Some(now());
                self.view.set_sync_error(None);
                if !active {
                    if self.proxy_engine.is_none()
                        || self
                            .view
                            .subscription
                            .as_ref()
                            .is_some_and(|s| s["status"] == "banned")
                    {
                        self.shutdown().await?;
                    }
                    if force_config {
                        return Err(Fault::local("套餐当前不可用，请检查流量和到期时间"));
                    }
                } else if self.proxy_engine.is_none() {
                    if let Err(error) = self.prepare_nodes(force_config).await {
                        if subscription::propagate_config_error(
                            &error,
                            force_config,
                            self.account.logged_in(),
                        ) {
                            return Err(error);
                        }
                        // A transient automatic refresh failure must not disable a valid cached core.
                    }
                }
                if self.view.profile.is_none() {
                    self.view.profile = self.account.get("user/profile").await.ok();
                }
                Ok(())
            }
            Err(e) => {
                if subscription::invalidates_session(&e) {
                    let _ = self.account.invalidate_session();
                }
                self.view.logged_in = self.account.logged_in();
                self.view.set_sync_error(Some(&e));
                if !self.view.logged_in {
                    let _ = self.shutdown().await;
                    self.view.profile = None;
                    self.view.subscription = None;
                    self.view.synced_at = None;
                }
                Err(e)
            }
        }
    }
    async fn prepare_nodes(&mut self, forced: bool) -> Result<(), Fault> {
        self.ensure_not_exiting()?;
        let request = {
            let mut nodes = self.nodes.lock().await;
            nodes.check_process();
            subscription::RefreshRequest {
                forced,
                engine_ready: nodes.engine.is_some(),
                last_success: nodes.view.subscription_synced_at,
                interval_seconds: nodes.view.subscription_interval_seconds,
                now: now(),
            }
        };
        if self.installing.load(Ordering::SeqCst) {
            return if forced {
                Err(Fault::local("正在安装应用更新，请稍后更新订阅"))
            } else {
                Ok(())
            };
        }
        if !request.due() {
            return Ok(());
        }
        let cached = {
            let mut nodes = self.nodes.lock().await;
            let cached = nodes.reusable_config().map(str::to_owned);
            nodes.view.loading = true;
            nodes.changed();
            cached
        };
        // Download outside the node lock: cached routes remain responsive during account requests.
        let shared = self.nodes.clone();
        let dir = self.dir.clone();
        let binary = self.binary.clone();
        let result = subscription::refresh(
            request,
            || self.account.config(cached),
            move |content| async move {
                let mut nodes = shared.lock().await;
                if nodes.reusable_config() == Some(content.as_str()) {
                    return Ok(());
                }
                nodes
                    .prepare(&dir, binary, &content)
                    .await
                    .map_err(Fault::from)
            },
            now,
        )
        .await;
        {
            let mut nodes = self.nodes.lock().await;
            match &result {
                Ok(Some(updated)) => nodes.view.subscription_synced_at = Some(*updated),
                Err(error) => {
                    nodes.routing.error = Some(error.message.clone());
                    nodes.view.error = Some(error.message.clone());
                }
                Ok(None) => {}
            }
            nodes.view.loading = false;
            nodes.changed();
        }
        if let Err(error) = &result {
            if subscription::invalidates_session(error) || !self.account.logged_in() {
                let _ = self.account.invalidate_session();
                // Credential deletion can fail; stop the live core regardless.
                let _ = self.shutdown().await;
                self.view.logged_in = false;
                self.view.profile = None;
                self.view.subscription = None;
                self.view.synced_at = None;
                self.view.set_sync_error(Some(error));
            } else if error.code == "SUBSCRIPTION_UNAVAILABLE" {
                let _ = self.shutdown().await;
                self.view.set_sync_error(Some(error));
            }
        }
        result.map(|_| ())
    }
    fn disconnect(&mut self) -> Result<(), Fault> {
        let stopped = self
            .proxy_engine
            .take()
            .map(|mut engine| engine.stop())
            .unwrap_or(Ok(()));
        self.proxy_bridge.take();
        self.view.proxy_id = None;
        self.view.proxy_relay = None;
        self.view.proxy_address = None;
        self.proxy_expires = 0;
        self.checks.reset(&mut self.view);
        let result = proxy::recover(&self.dir);
        self.view.connection = "disconnected".into();
        self.view.connection_error = result.as_ref().err().cloned();
        result.and(stopped).map_err(Fault::from)
    }
    async fn shutdown(&mut self) -> Result<(), Fault> {
        let recovery = self.disconnect();
        let stopped = self.nodes.lock().await.stop().map_err(Fault::from);
        // Expired/revoked accounts cannot keep using a live core even if proxy restoration fails.
        recovery.and(stopped)
    }
    async fn active_controller(&mut self) -> Option<(engine::Controller, Option<u64>)> {
        if self.view.connection != "connected" {
            return None;
        }
        if let Some(engine) = &self.proxy_engine {
            return Some(((**engine).clone(), None));
        }
        let nodes = self.nodes.lock().await;
        self.checks
            .reconcile_route(&mut self.view, nodes.route_revision);
        Some((nodes.engine.as_deref()?.clone(), Some(nodes.route_revision)))
    }

    async fn complete_check(&mut self, pending: PendingCheck, result: Result<(), String>) {
        let same = self
            .active_controller()
            .await
            .is_some_and(|(control, _)| control == pending.control);
        finish_check(
            &mut self.view,
            self.checks.generation,
            pending.generation,
            same,
            result,
        );
    }

    async fn check_process(&mut self) {
        if let Some(engine) = self.proxy_engine.as_mut() {
            if self.proxy_expires <= now() || !engine.alive() {
                let _ = self.disconnect();
                self.view.connection_error =
                    Some("代理到期或连接组件已退出，请续费或重新连接".into());
            } else {
                return;
            }
        }
        let mut nodes = self.nodes.lock().await;
        nodes.check_process();
        self.checks
            .reconcile_route(&mut self.view, nodes.route_revision);
        if nodes.engine.is_none() && self.view.connection == "connected" {
            drop(nodes);
            let _ = self.disconnect();
            self.view
                .connection_error
                .get_or_insert("连接组件已退出，系统代理已尝试恢复，请重新连接".into());
        }
    }
}
struct AppState(Arc<Mutex<Runtime>>, Arc<Mutex<nodes::Nodes>>);

fn begin_exit(exiting: &AtomicU8) -> Result<(), Fault> {
    exiting
        .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
        .map(|_| ())
        .map_err(|_| Fault::local("应用正在退出，请稍候"))
}

#[tauri::command]
async fn restart_as_admin(state: State<'_, AppState>) -> Result<View, Fault> {
    #[cfg(not(windows))]
    {
        let _ = state;
        Err(Fault::local("当前系统无需以管理员身份重启"))
    }
    #[cfg(windows)]
    {
        let mut rt = state.0.lock().await;
        if tun::is_elevated() == Some(true) {
            rt.view.tun_elevated = Some(true);
            rt.view.tun_fault = None;
            return Ok(rt.view.clone());
        }
        if rt.installing.load(Ordering::SeqCst) || updates::prevent_exit(&rt.app) {
            return Err(Fault::local("正在更新，请稍候再重启"));
        }
        begin_exit(&rt.exiting)?;
        rt.cancel_browser_attempt();
        if let Err(error) = rt.shutdown().await {
            rt.exiting.store(0, Ordering::SeqCst);
            return Err(error);
        }
        match tauri::async_runtime::spawn_blocking(|| tun::spawn_elevated_self(std::process::id()))
            .await
        {
            Ok(Ok(())) => {
                rt.exiting.store(2, Ordering::SeqCst);
                let app = rt.app.clone();
                let view = rt.view.clone();
                drop(rt);
                app.exit(0);
                Ok(view)
            }
            result => {
                rt.exiting.store(0, Ordering::SeqCst);
                if rt.account.logged_in() {
                    let _ = rt.sync_subscription(false).await;
                }
                Err(Fault::local(
                    if matches!(result, Ok(Err(tun::ElevateError::Cancelled))) {
                        "已取消管理员授权，当前仍可使用系统代理连接"
                    } else {
                        "无法启动管理员窗口，请从托盘退出后右键“以管理员身份运行”"
                    },
                ))
            }
        }
    }
}

#[tauri::command]
async fn snapshot(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    rt.check_process().await;
    Ok(rt.view.clone())
}
// Network waits stay outside Runtime's lock so cancel and UI snapshots remain responsive.
async fn browser_login_job(
    state: Arc<Mutex<Runtime>>,
    attempt: String,
    mut session: BrowserSession,
) {
    let result = session.start().await;
    {
        let mut rt = state.lock().await;
        if rt.browser_attempt.as_deref() != Some(&attempt) {
            drop(rt);
            if result.is_ok() {
                session.cancel().await;
            }
            return;
        }
        if let Err(error) = result {
            rt.browser_attempt = None;
            rt.view.browser_login = Some(BrowserView {
                registration: session.registration,
                phase: "error".into(),
                expires_at: None,
                error: Some(error.message),
            });
            return;
        }
        rt.browser_session = Some(session.clone());
        use tauri_plugin_opener::OpenerExt;
        let error = rt
            .app
            .opener()
            .open_url(session.url(), None::<&str>)
            .err()
            .map(|_| "浏览器未能打开，请点击“重新打开浏览器”".into());
        rt.view.browser_login = Some(BrowserView {
            registration: session.registration,
            phase: "waiting".into(),
            expires_at: Some(now() + session.remaining()),
            error,
        });
    }
    loop {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if state.lock().await.browser_attempt.as_deref() != Some(&attempt) {
            return;
        }
        let result = session.poll().await;
        let mut rt = state.lock().await;
        if rt.browser_attempt.as_deref() != Some(&attempt) {
            drop(rt);
            if let Ok(Some(tokens)) = result {
                session.discard(&tokens).await;
            }
            return;
        }
        match result {
            Ok(None) => continue,
            Ok(Some(tokens)) => {
                rt.browser_attempt = None;
                rt.browser_session = None;
                match rt
                    .account
                    .save_tokens(tokens, credentials::Access::UserInitiated)
                    .await
                {
                    Ok(()) => {
                        rt.view = View {
                            capture_mode: rt.view.capture_mode,
                            ..View::default()
                        };
                        rt.view.logged_in = true;
                        let _ = rt.sync().await;
                        if let Some(window) = rt.app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    Err(error) => {
                        rt.view.browser_login = Some(BrowserView {
                            registration: session.registration,
                            phase: "error".into(),
                            expires_at: None,
                            error: Some(error.message),
                        });
                    }
                }
                return;
            }
            Err(error) => {
                rt.browser_attempt = None;
                rt.browser_session = None;
                rt.view.browser_login = Some(BrowserView {
                    registration: session.registration,
                    phase: "error".into(),
                    expires_at: None,
                    error: Some(error.message),
                });
                drop(rt);
                // Do not retry an ambiguous exchange: the server may have already consumed it.
                session.cancel().await;
                return;
            }
        }
    }
}
#[tauri::command]
async fn begin_browser_login(
    state: State<'_, AppState>,
    registration: Option<bool>,
) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    let registration = registration.unwrap_or(false);
    if rt.browser_attempt.is_some()
        && rt
            .view
            .browser_login
            .as_ref()
            .is_some_and(|view| view.registration == registration)
    {
        return Ok(rt.view.clone());
    }
    let mut session = rt.account.browser_session()?;
    session.registration = registration;
    if let Some(previous) = rt.browser_session.take() {
        tauri::async_runtime::spawn(async move {
            previous.cancel().await;
        });
    }
    let attempt = uuid::Uuid::new_v4().to_string();
    rt.browser_attempt = Some(attempt.clone());
    rt.view.browser_login = Some(BrowserView {
        registration,
        phase: "starting".into(),
        expires_at: None,
        error: None,
    });
    tauri::async_runtime::spawn(browser_login_job(state.0.clone(), attempt, session));
    Ok(rt.view.clone())
}
#[tauri::command]
async fn cancel_browser_login(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    rt.cancel_browser_attempt();
    Ok(rt.view.clone())
}
#[tauri::command]
async fn reopen_browser_login(state: State<'_, AppState>) -> Result<View, Fault> {
    use tauri_plugin_opener::OpenerExt;
    let mut rt = state.0.lock().await;
    let session = rt
        .browser_session
        .as_ref()
        .ok_or_else(|| Fault::local("请重新发起登录"))?;
    rt.app
        .opener()
        .open_url(session.url(), None::<&str>)
        .map_err(|_| Fault::local("无法打开浏览器，请检查默认浏览器设置"))?;
    if let Some(view) = rt.view.browser_login.as_mut() {
        view.error = None;
    }
    Ok(rt.view.clone())
}
#[tauri::command]
async fn restore_session(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    if rt.browser_attempt.is_some() {
        return Err(Fault::local("请先完成或取消浏览器登录"));
    }
    match rt.account.resume(credentials::Access::UserInitiated) {
        Ok(saved) => {
            rt.view.session_needs_unlock = false;
            rt.view.set_sync_error(None);
            rt.view.logged_in = saved;
            let _ = rt.sync().await;
            Ok(rt.view.clone())
        }
        Err(e) => {
            rt.view.session_needs_unlock = e.code == "CREDENTIALS_LOCKED";
            rt.view.set_sync_error(Some(&e));
            Err(e)
        }
    }
}
#[tauri::command]
async fn refresh(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    rt.sync().await?;
    Ok(rt.view.clone())
}
#[tauri::command]
async fn refresh_subscription(state: State<'_, AppState>) -> Result<nodes::NodeView, Fault> {
    let mut rt = state.0.lock().await;
    rt.sync_subscription(true).await?;
    let nodes = rt.nodes.lock().await;
    Ok(nodes.view.clone())
}
#[tauri::command]
async fn set_subscription_interval(
    state: State<'_, AppState>,
    seconds: u64,
) -> Result<nodes::NodeView, Fault> {
    let mut nodes = state.1.lock().await;
    nodes.set_subscription_interval(seconds)?;
    Ok(nodes.view.clone())
}
#[tauri::command]
async fn logout(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    rt.shutdown().await?;
    rt.account.logout().await?;
    rt.view = View {
        capture_mode: rt.view.capture_mode,
        ..View::default()
    };
    Ok(rt.view.clone())
}
#[tauri::command]
async fn connect(state: State<'_, AppState>) -> Result<View, Fault> {
    let (view, pending) = {
        let mut rt = state.0.lock().await;
        let (_, pending) = rt.connect_to(None).await?;
        (rt.view.clone(), pending)
    };
    if let Some(pending) = pending {
        spawn_connection_check(state.0.clone(), pending);
    }
    Ok(view)
}

#[tauri::command]
async fn select_and_connect(
    state: State<'_, AppState>,
    group: String,
    name: String,
) -> Result<SelectConnectionView, Fault> {
    // Serialize connection/logout actions with Runtime, always before acquiring Nodes.
    let (result, pending) = {
        let mut rt = state.0.lock().await;
        let (nodes, pending) = rt.connect_to(Some((group, name))).await?;
        (
            SelectConnectionView {
                view: rt.view.clone(),
                nodes,
            },
            pending,
        )
    };
    if let Some(pending) = pending {
        spawn_connection_check(state.0.clone(), pending);
    }
    Ok(result)
}

#[tauri::command]
async fn set_capture_mode(state: State<'_, AppState>, mode: CaptureMode) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    if rt.view.connection == "connected" {
        return Err(Fault::local("请先断开，再切换接管方式"));
    }
    mode.save(&rt.dir)?;
    rt.view.capture_mode = mode;
    Ok(rt.view.clone())
}

#[tauri::command]
async fn disconnect(state: State<'_, AppState>) -> Result<View, Fault> {
    let mut rt = state.0.lock().await;
    let mut nodes = rt.nodes.lock().await;
    let restore = if nodes.engine.as_ref().is_some_and(|e| e.tun) {
        nodes.set_tun(false).await
    } else {
        Ok(())
    };
    drop(nodes);
    rt.disconnect()?;
    restore?;
    Ok(rt.view.clone())
}
#[tauri::command]
async fn check_connection(state: State<'_, AppState>) -> Result<View, Fault> {
    let (pending, expected) = {
        let mut guard = state.0.lock().await;
        let rt = &mut *guard;
        let (control, route) = rt
            .active_controller()
            .await
            .ok_or_else(|| Fault::local("请先连接"))?;
        let generation = rt.checks.begin(&mut rt.view, route);
        (
            PendingCheck {
                tun: rt.view.proxy_id.is_none() && rt.view.capture_mode == CaptureMode::Tun,
                control,
                generation,
            },
            rt.view.proxy_address.clone(),
        )
    };
    let result = match expected {
        Some(address) => residential::check_exit(&pending.control, &address).await,
        None => pending.control.check_path(pending.tun).await,
    };
    let mut rt = state.0.lock().await;
    rt.complete_check(pending, result).await;
    Ok(rt.view.clone())
}
#[tauri::command]
async fn open_link(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    target: String,
) -> Result<(), Fault> {
    use tauri_plugin_opener::OpenerExt;
    let url = match target.as_str() {
        "navigation" => "https://capybarahub.fyi/".into(),
        "releases" => "https://github.com/nanashiwang/Xboard/releases?q=capybara".into(),
        "account" | "plans" | "wallet" | "support" | "register" | "invite" => {
            let mut rt = state.0.lock().await;
            rt.account.select_origin(false).await?;
            let path = match target.as_str() {
                "account" => "dashboard",
                "wallet" => "profile",
                "plans" => "plan",
                "support" => "ticket",
                "register" => "register",
                _ => "invite",
            };
            format!("{}/#/{path}", rt.account.origin())
        }
        _ => return Err(Fault::local("不支持的链接")),
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| Fault::local("无法打开浏览器，请访问 capybarahub.fyi"))
}
mod entries;
mod store;

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--capybara-engine")) {
        std::process::exit(engine::worker_main())
    }
    tun::wait_for_previous_exit_from_args();
    let exiting = Arc::new(AtomicU8::new(0));
    let runtime_exiting = exiting.clone();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            desktop::activate(app, args.into_iter());
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("Capybara")
                .arg(desktop::AUTOSTART_ARG)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                desktop::close_window(window);
            }
        })
        .setup(move |app| {
            desktop::setup(app.handle());
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
            }
            let data_source = if cfg!(debug_assertions) {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/geoip.metadb")
            } else {
                app.path().resource_dir()?.join("geoip.metadb")
            };
            let data = std::fs::read(data_source)?;
            use sha2::{Digest, Sha256};
            if format!("{:x}", Sha256::digest(&data))
                != "646d077cc2b43a8abf1b853006f0ac29f03263a1656ba8c247aa621ebcf94c66"
            {
                return Err("地理规则数据校验失败，请重新安装完整客户端".into());
            }
            private_write(&dir.join("geoip.metadb"), &data).map_err(std::io::Error::other)?;
            let mut view = View {
                capture_mode: CaptureMode::load(&dir),
                connection_error: proxy::recover(&dir).err(),
                ..View::default()
            };
            let mut account = Account::new(&dir).map_err(std::io::Error::other)?;
            match account.resume(credentials::Access::Background) {
                Ok(saved) => view.logged_in = saved,
                Err(e) => {
                    view.session_needs_unlock = e.code == "CREDENTIALS_LOCKED";
                    view.set_sync_error(Some(&e));
                }
            }
            let binary = if cfg!(debug_assertions) {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("binaries")
                    .join(format!(
                        "mihomo-{}{}",
                        host_target(),
                        if cfg!(windows) { ".exe" } else { "" }
                    ))
            } else {
                std::env::current_exe()?
                    .parent()
                    .ok_or("无法定位内核")?
                    .join(if cfg!(windows) {
                        "mihomo.exe"
                    } else {
                        "mihomo"
                    })
            };
            let installing = Arc::new(std::sync::atomic::AtomicBool::new(false));
            updates::start(app.handle(), &dir, installing.clone());
            let nodes = Arc::new(Mutex::new(nodes::Nodes::new(&dir)));
            let state = Arc::new(Mutex::new(Runtime {
                proxy_engine: None,
                proxy_bridge: None,
                proxy_expires: 0,
                proxy_revision: 0,
                account,
                browser_attempt: None,
                browser_session: None,
                nodes: nodes.clone(),
                dir,
                binary,
                view,
                installing,
                exiting: runtime_exiting,
                app: app.handle().clone(),
                checks: ConnectionChecks::default(),
            }));
            app.manage(AppState(state.clone(), nodes));
            tauri::async_runtime::spawn(async move {
                let mut ticks = tokio::time::interval(Duration::from_secs(30));
                ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    ticks.tick().await;
                    let mut rt = state.lock().await;
                    if rt.exiting.load(Ordering::SeqCst) != 0 {
                        continue;
                    }
                    rt.check_process().await;
                    let _ = rt.sync().await;
                }
            });
            desktop::activate(app.handle(), std::env::args());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            residential::residential_request,
            invite::invite_request,
            desktop::desktop_settings,
            desktop::set_autostart,
            snapshot,
            begin_browser_login,
            cancel_browser_login,
            reopen_browser_login,
            restore_session,
            refresh,
            refresh_subscription,
            set_subscription_interval,
            logout,
            connect,
            select_and_connect,
            set_capture_mode,
            restart_as_admin,
            disconnect,
            routing::routing_snapshot,
            routing::save_routing,
            nodes::nodes_snapshot,
            nodes::select_route,
            nodes::test_nodes,
            check_connection,
            open_link,
            notices::fetch_notices,
            notices::open_notice_link,
            store::store_request,
            updates::update_snapshot,
            updates::check_updates,
            updates::dismiss_update,
            updates::show_update,
            updates::install_update
        ]);
    let app = builder
        .build(tauri::generate_context!())
        .expect("卡皮巴拉初始化失败");
    app.run(move |handle, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            desktop::show_main(handle);
        }
        if let tauri::RunEvent::ExitRequested { api, .. } = event {
            if updates::prevent_exit(handle) {
                api.prevent_exit();
                return;
            }
            if exiting.load(Ordering::SeqCst) == 2 {
                return;
            }
            api.prevent_exit();
            if begin_exit(&exiting).is_err() {
                return;
            }
            let state = handle.state::<AppState>().0.clone();
            let app = handle.clone();
            let flag = exiting.clone();
            tauri::async_runtime::spawn(async move {
                let mut rt = state.lock().await;
                if rt.shutdown().await.is_ok() {
                    flag.store(2, Ordering::SeqCst);
                    app.exit(0);
                } else {
                    flag.store(0, Ordering::SeqCst);
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            });
        }
    });
}
fn host_target() -> &'static str {
    if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "aarch64-apple-darwin"
        } else {
            "x86_64-apple-darwin"
        }
    } else if cfg!(target_os = "windows") {
        if cfg!(target_arch = "aarch64") {
            "aarch64-pc-windows-msvc"
        } else {
            "x86_64-pc-windows-msvc"
        }
    } else if cfg!(target_arch = "aarch64") {
        "aarch64-unknown-linux-gnu"
    } else {
        "x86_64-unknown-linux-gnu"
    }
}

#[cfg(test)]
mod connection_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn network_failure_after_subscription_rejection_has_no_usable_snapshot() {
        let mut view = View {
            subscription: Some(serde_json::json!({"status": "active"})),
            synced_at: Some(now()),
            ..View::default()
        };
        for code in ["SUBSCRIPTION_UNAVAILABLE", "NETWORK_TIMEOUT"] {
            view.set_sync_error(Some(&Fault {
                code: code.into(),
                message: code.into(),
            }));
        }
        assert!(view.subscription.is_none());
        assert!(view.synced_at.is_none());
    }

    #[test]
    fn failed_proxy_activation_does_not_connect_or_probe() {
        let mut view = View::default();
        let error = activate_connection(&mut view, || Err("系统代理启用失败".into()))
            .err()
            .unwrap();
        assert_eq!(error.message, "系统代理启用失败");
        assert_eq!(view.connection, "disconnected");
        assert!(!view.connection_checking);
    }

    #[test]
    fn connected_switch_never_reactivates_proxy_or_probes() {
        let mut view = View {
            connection: "connected".into(),
            ..View::default()
        };
        let enabled = Cell::new(false);
        let probe = activate_connection(&mut view, || {
            enabled.set(true);
            Err("不应再次设置代理".into())
        })
        .unwrap();
        assert!(!probe && !enabled.get());
        assert_eq!(view.connection, "connected");
        assert!(!view.connection_checking);
    }

    #[test]
    fn activation_reports_connected_at_once_and_clears_the_previous_error() {
        let mut view = View {
            connection_error: Some("上次连接失败".into()),
            tun_fault: Some(TunFaultKind::PermissionDenied),
            ..View::default()
        };
        assert!(activate_connection(&mut view, || Ok(())).unwrap());
        assert_eq!(view.connection, "connected");
        assert!(view.connection_error.is_none());
        assert_eq!(view.tun_fault, None);
        assert!(view.connection_checking);
    }

    #[test]
    fn tun_permission_preflight_keeps_the_current_connection_and_skips_unknown_tokens() {
        let mut view = View {
            capture_mode: CaptureMode::Tun,
            connection: "connected".into(),
            proxy_id: Some(7),
            ..View::default()
        };
        let fault = view.check_tun_permission(Some(false)).unwrap_err();
        assert_eq!(fault.code, "TUN_ELEVATION_REQUIRED");
        assert_eq!(view.tun_elevated, Some(false));
        assert_eq!(view.tun_fault, Some(TunFaultKind::ElevationRequired));
        assert_eq!(
            (view.connection.as_str(), view.proxy_id),
            ("connected", Some(7))
        );
        for allowed in [Some(true), None] {
            view.check_tun_permission(allowed).unwrap();
        }
        view.capture_mode = CaptureMode::System;
        view.check_tun_permission(Some(false)).unwrap();
    }

    #[test]
    fn exit_and_elevation_share_one_gate_with_retry_after_cancellation() {
        let flag = AtomicU8::new(0);
        begin_exit(&flag).unwrap();
        assert_eq!(flag.load(Ordering::SeqCst), 1);
        assert_eq!(
            begin_exit(&flag).unwrap_err().message,
            "应用正在退出，请稍候"
        );
        flag.store(0, Ordering::SeqCst);
        begin_exit(&flag).unwrap();
        flag.store(2, Ordering::SeqCst);
        assert!(begin_exit(&flag).is_err());
        assert_eq!(flag.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn probe_result_applies_only_to_the_connection_that_started_it() {
        let checking = || View {
            connection: "connected".into(),
            connection_checking: true,
            ..View::default()
        };
        let mut view = checking();
        finish_check(&mut view, 3, 3, true, Err("线路检测失败".into()));
        assert_eq!(view.connection, "connected");
        assert_eq!(view.connection_error.as_deref(), Some("线路检测失败"));
        assert!(!view.connection_checking);

        let mut view = checking();
        finish_check(&mut view, 3, 3, true, Ok(()));
        assert!(view.connection_error.is_none() && !view.connection_checking);

        for (current, same) in [(4, true), (3, false)] {
            let mut view = checking();
            finish_check(&mut view, current, 3, same, Err("过期结果".into()));
            assert!(view.connection_error.is_none() && view.connection_checking);
        }

        let mut view = View::default();
        finish_check(&mut view, 3, 3, true, Err("已断开".into()));
        assert!(view.connection_error.is_none());
    }

    #[test]
    fn route_switch_and_reconnect_discard_checks_on_a_reused_controller() {
        let mut view = View {
            connection: "connected".into(),
            ..View::default()
        };
        let mut checks = ConnectionChecks::default();
        let background = checks.begin(&mut view, Some(1));
        checks.reconcile_route(&mut view, 2);
        finish_check(
            &mut view,
            checks.generation,
            background,
            true,
            Err("旧线路".into()),
        );
        assert!(!view.connection_checking && view.connection_error.is_none());

        let manual = checks.begin(&mut view, Some(2));
        checks.reset(&mut view); // disconnect
        let reconnect = checks.begin(&mut view, Some(2));
        finish_check(
            &mut view,
            checks.generation,
            manual,
            true,
            Err("旧连接".into()),
        );
        assert!(view.connection_checking && view.connection_error.is_none());

        let latest = checks.begin(&mut view, Some(2));
        finish_check(&mut view, checks.generation, reconnect, true, Ok(()));
        assert!(view.connection_checking);
        finish_check(
            &mut view,
            checks.generation,
            latest,
            true,
            Err("当前线路".into()),
        );
        assert_eq!(view.connection_error.as_deref(), Some("当前线路"));
        checks.reconcile_route(&mut view, 3);
        assert!(view.connection_error.is_none() && !view.connection_checking);
    }

    #[test]
    fn recent_active_subscription_skips_the_blocking_sync() {
        let fresh = || View {
            synced_at: Some(1_000),
            subscription: Some(serde_json::json!({"status": "active", "expires_at": null})),
            ..View::default()
        };
        assert!(subscription_fresh(&fresh(), true, 1_000));
        assert!(subscription_fresh(&fresh(), true, 1_060));
        assert!(!subscription_fresh(&fresh(), true, 1_061));
        assert!(!subscription_fresh(&fresh(), true, 999), "clock rollback");
        assert!(
            !subscription_fresh(&fresh(), false, 1_010),
            "core not ready"
        );
        let mut view = fresh();
        view.sync_error = Some("网络超时".into());
        assert!(!subscription_fresh(&view, true, 1_010));
        let mut view = fresh();
        view.subscription = Some(serde_json::json!({"status": "traffic_exhausted"}));
        assert!(!subscription_fresh(&view, true, 1_010));
        let mut view = fresh();
        for (expires, reusable) in [
            ("1970-01-01T00:16:50Z", false),
            ("1970-01-01T00:16:51Z", true),
            ("invalid", false),
        ] {
            view.subscription = Some(serde_json::json!({"status":"active","expires_at":expires}));
            assert_eq!(subscription_fresh(&view, true, 1_010), reusable);
        }
        let mut view = fresh();
        view.synced_at = None;
        assert!(!subscription_fresh(&view, true, 1_010));
    }
}
