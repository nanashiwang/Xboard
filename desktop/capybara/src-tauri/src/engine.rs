#[cfg(test)]
mod startup_diagnostics;
mod worker;
use crate::{
    account::{self, Fault},
    private_write,
    routing::{RoutingMode, RoutingSettings},
    tun::TunFaultKind,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[cfg(test)]
use std::{
    io::Write,
    process::{Child, Stdio},
    time::Instant,
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
pub use worker::worker_main;
use worker::WorkerHandle;
#[derive(Serialize, Deserialize)]
struct Launch {
    dir: PathBuf,
    tun: bool,
    binary: PathBuf,
    port: u16,
    api: u16,
    secret: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Route {
    pub group: String,
    pub selected: String,
    pub choices: Vec<String>,
}
pub struct Engine {
    pub tun: bool,
    worker: WorkerHandle,
    control: Controller,
    content: String,
    settings: RoutingSettings,
}
#[derive(Clone, PartialEq, Eq)]
pub struct Controller {
    pub port: u16,
    api: u16,
    secret: String,
}
struct ExpectedConfig {
    require_tun: bool,
    mode: String,
    port: u16,
    targets: Vec<String>,
    global_choices: Vec<String>,
    rule_count: usize,
}
impl ExpectedConfig {
    fn from_yaml(content: &str) -> Result<Self, String> {
        let config: serde_yaml::Value =
            serde_yaml::from_str(content).map_err(|_| "无法读取内核启动配置")?;
        let mode = config["mode"]
            .as_str()
            .ok_or("内核启动模式无效")?
            .to_owned();
        let port = config["mixed-port"]
            .as_u64()
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .ok_or("内核启动端口无效")?;
        let mut targets = Vec::new();
        for key in ["proxies", "proxy-groups"] {
            for item in config[key].as_sequence().ok_or("内核启动节点无效")? {
                targets.push(
                    item["name"]
                        .as_str()
                        .ok_or("内核启动节点名称无效")?
                        .to_owned(),
                );
            }
        }
        let global = config["proxy-groups"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|group| group["name"].as_str() == Some("GLOBAL"))
            .ok_or("内核缺少全局分流组")?;
        let global_choices: Vec<String> = global["proxies"]
            .as_sequence()
            .ok_or("内核全局节点无效")?
            .iter()
            .map(|v| v.as_str().map(str::to_owned).ok_or("内核全局节点无效"))
            .collect::<Result<_, _>>()?;
        if global_choices.is_empty() {
            return Err("内核缺少全局代理节点".into());
        }
        let rule_count = config["rules"]
            .as_sequence()
            .ok_or("内核启动规则无效")?
            .len();
        Ok(Self {
            require_tun: config["tun"]["enable"].as_bool() == Some(true),
            mode,
            port,
            targets,
            global_choices,
            rule_count,
        })
    }
    fn general_mismatch(&self, general: &Value) -> Option<&'static str> {
        if general["mode"].as_str() != Some(self.mode.as_str()) {
            return Some("mode_mismatch");
        }
        if self.require_tun {
            match general["tun"]["enable"].as_bool() {
                Some(true) => (),
                Some(false) => return Some("tun_enable=false"),
                None => return Some("tun_enable_missing_or_invalid"),
            }
        }
        (general["mixed-port"].as_u64() != Some(u64::from(self.port))).then_some("port_mismatch")
    }
    fn proxies_mismatch(&self, proxies: &Value) -> Option<&'static str> {
        let map = &proxies["proxies"];
        if !self.targets.iter().all(|name| map[name].is_object()) {
            return Some("proxies_mismatch");
        }
        let global = &map["GLOBAL"];
        if global["type"] != "Selector" {
            return Some("global_type_mismatch");
        }
        if global["now"].as_str() != self.global_choices.first().map(String::as_str) {
            return Some("global_selection_mismatch");
        }
        (global["all"] != json!(self.global_choices)).then_some("global_choices_mismatch")
    }
    fn rules_mismatch(&self, rules: &Value) -> Option<&'static str> {
        (rules["rules"].as_array().map(Vec::len) != Some(self.rule_count))
            .then_some("rules_mismatch")
    }
    fn matches(&self, general: &Value, proxies: &Value, rules: &Value) -> bool {
        self.general_mismatch(general).is_none()
            && self.proxies_mismatch(proxies).is_none()
            && self.rules_mismatch(rules).is_none()
    }
}
impl std::ops::Deref for Engine {
    type Target = Controller;
    fn deref(&self) -> &Controller {
        &self.control
    }
}
#[allow(unused_mut)]
fn cmd(binary: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(binary);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c
}
fn port() -> Result<u16, String> {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|s| s.local_addr())
        .map(|a| a.port())
        .map_err(|_| "无法分配本地连接端口".into())
}
#[cfg(test)]
fn sanitize(content: &str, port: u16, api: u16, secret: &str) -> Result<String, String> {
    sanitize_routing(content, port, api, secret, &RoutingSettings::default())
}
pub fn routing_targets(content: &str) -> Result<Vec<String>, String> {
    let source: serde_yaml::Mapping =
        serde_yaml::from_str(content).map_err(|_| "订阅配置格式无效")?;
    let mut targets = Vec::new();
    for key in ["proxy-groups", "proxies"] {
        if let Some(items) = source
            .get(serde_yaml::Value::String(key.into()))
            .and_then(|v| v.as_sequence())
        {
            for item in items {
                if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                    if !["DIRECT", "REJECT", "GLOBAL"].contains(&name)
                        && !name.chars().any(|c| c.is_control() || c == ',')
                        && !targets.iter().any(|v| v == name)
                    {
                        targets.push(name.to_owned());
                    }
                }
            }
        }
    }
    Ok(targets)
}
pub fn global_targets(content: &str) -> Result<Vec<String>, String> {
    let source: serde_yaml::Mapping =
        serde_yaml::from_str(content).map_err(|_| "订阅配置格式无效")?;
    Ok(source
        .get(serde_yaml::Value::String("proxies".into()))
        .and_then(|v| v.as_sequence())
        .into_iter()
        .flatten()
        .filter_map(|proxy| proxy.get("name").and_then(|v| v.as_str()))
        .filter(|name| {
            !["DIRECT", "REJECT", "GLOBAL"].contains(name)
                && !name.chars().any(|c| c.is_control() || c == ',')
        })
        .map(str::to_owned)
        .collect())
}
// Global applies to public destinations; private networks must remain reachable locally.
const PRIVATE_RULES: &[&str] = &[
    "DOMAIN-SUFFIX,localhost,DIRECT",
    "DOMAIN-SUFFIX,local,DIRECT",
    "IP-CIDR,10.0.0.0/8,DIRECT",
    "IP-CIDR,100.64.0.0/10,DIRECT",
    "IP-CIDR,127.0.0.0/8,DIRECT",
    "IP-CIDR,169.254.0.0/16,DIRECT",
    "IP-CIDR,172.16.0.0/12,DIRECT",
    "IP-CIDR,192.168.0.0/16,DIRECT",
    "IP-CIDR6,::1/128,DIRECT",
    "IP-CIDR6,fc00::/7,DIRECT",
    "IP-CIDR6,fe80::/10,DIRECT",
];
fn core_mode(mode: RoutingMode) -> &'static str {
    match mode {
        RoutingMode::Global => "rule",
        _ => mode.as_str(),
    }
}
fn sanitize_routing(
    content: &str,
    port: u16,
    api: u16,
    secret: &str,
    settings: &RoutingSettings,
) -> Result<String, String> {
    runtime_config(content, port, api, secret, settings, false)
}
fn runtime_config(
    content: &str,
    port: u16,
    api: u16,
    secret: &str,
    settings: &RoutingSettings,
    tun: bool,
) -> Result<String, String> {
    settings.validate(Some(&routing_targets(content)?))?;
    let source: serde_yaml::Mapping =
        serde_yaml::from_str(content).map_err(|_| "订阅配置格式无效")?;
    // Keep only subscription data and rule semantics; never inherit listeners, TUN, scripts or local paths.
    let mut output = serde_yaml::Mapping::new();
    for key in [
        "proxies",
        "proxy-groups",
        "rules",
        "dns",
        "hosts",
        "unified-delay",
        "tcp-concurrent",
        "ipv6",
    ] {
        if let Some(v) = source.get(serde_yaml::Value::String(key.into())) {
            output.insert(key.into(), v.clone());
        }
    }
    if let Some(proxies) = output
        .get(serde_yaml::Value::String("proxies".into()))
        .and_then(|v| v.as_sequence())
    {
        if proxies.is_empty() {
            return Err("当前套餐没有可用线路".into());
        }
        for p in proxies {
            for key in [
                "private-key-path",
                "certificate-path",
                "ca-cert",
                "ca-cert-path",
            ] {
                if p.get(key).is_some() {
                    return Err("订阅包含不支持的本地证书路径".into());
                }
            }
        }
    } else {
        return Err("当前套餐没有可用线路".into());
    }
    // Define GLOBAL in the configuration itself, so a live global-mode reload never briefly
    // exposes Mihomo's implicit DIRECT default before a later controller selection arrives.
    let mut global_choices = global_targets(content)?;
    if let Some(target) = &settings.global_target {
        if !global_choices.contains(target) {
            return Err("全局代理目标必须是当前订阅中的节点".into());
        }
        global_choices.retain(|name| name != target);
        global_choices.insert(0, target.clone());
    }
    if global_choices.is_empty() {
        return Err("当前没有可用的代理节点".into());
    }
    let groups = output
        .entry(serde_yaml::Value::String("proxy-groups".into()))
        .or_insert_with(|| serde_yaml::Value::Sequence(vec![]));
    let groups = groups.as_sequence_mut().ok_or("订阅分流组格式无效")?;
    groups.retain(|group| group.get("name").and_then(|value| value.as_str()) != Some("GLOBAL"));
    groups.push(
        serde_yaml::to_value(json!({"name":"GLOBAL", "type":"select", "proxies":global_choices}))
            .map_err(|_| "无法生成全局分流组")?,
    );
    for (key, value) in [
        ("mixed-port", json!(port)),
        ("port", json!(0)),
        ("socks-port", json!(0)),
        ("redir-port", json!(0)),
        ("tproxy-port", json!(0)),
        ("allow-lan", json!(false)),
        ("bind-address", json!("127.0.0.1")),
        ("mode", json!(core_mode(settings.mode))),
        ("log-level", json!(if tun { "error" } else { "silent" })),
        ("external-controller", json!(format!("127.0.0.1:{api}"))),
        ("secret", json!(secret)),
        ("tun", json!({"enable":false})),
        (
            "profile",
            json!({"store-selected":false,"store-fake-ip":false}),
        ),
    ] {
        output.insert(
            key.into(),
            serde_yaml::to_value(value).map_err(|_| "无法生成配置")?,
        );
    }
    if let Some(dns) = output
        .get_mut(serde_yaml::Value::String("dns".into()))
        .and_then(|v| v.as_mapping_mut())
    {
        dns.remove(serde_yaml::Value::String("listen".into()));
        // Direct connections should use the same resolver as other local applications.
        // Preserve an explicit subscription choice and all public/proxy DNS policies.
        dns.entry(serde_yaml::Value::String("direct-nameserver".into()))
            .or_insert_with(|| serde_yaml::to_value(["system"]).unwrap());
    }
    if tun {
        let mut device = json!({
            "enable": true, "stack": "gvisor", "mtu": 1500,
            "device": "Capybara", "auto-route": true, "auto-detect-interface": true,
            "dns-hijack": ["any:53", "tcp://any:53"]
        });
        if cfg!(target_os = "linux") {
            device["iproute2-table-index"] = json!(33028);
            device["iproute2-rule-index"] = json!(12280);
            device["include-interface"] = json!(["lo"]);
        }
        if cfg!(target_os = "macos") {
            // The authorization helper supplies the configured utun socket on fd 3.
            device["device"] = json!("");
            device["file-descriptor"] = json!(3);
            device["recvmsgx"] = json!(false);
            device["auto-route"] = json!(false);
        }
        output.insert("tun".into(), serde_yaml::to_value(device).unwrap());
        output.insert("ipv6".into(), true.into());
        let dns = output
            .entry("dns".into())
            .or_insert_with(|| serde_yaml::Mapping::new().into())
            .as_mapping_mut()
            .ok_or("订阅 DNS 配置无效")?;
        dns.insert("enable".into(), true.into());
        dns.insert("fake-ip-range".into(), "198.18.0.1/16".into());
        dns.entry("nameserver".into())
            .or_insert_with(|| serde_yaml::to_value(["https://1.1.1.1/dns-query"]).unwrap());
    }
    // User overrides remain first in rule mode. Private IP rules must resolve domains:
    // no-resolve would miss an intranet name resolved only by a later GEOIP rule.
    let existing = output
        .entry(serde_yaml::Value::String("rules".into()))
        .or_insert_with(|| serde_yaml::Value::Sequence(vec![]));
    let rules = existing.as_sequence_mut().ok_or("订阅规则格式无效")?;
    if settings.mode == RoutingMode::Global {
        *rules = PRIVATE_RULES.iter().map(|rule| (*rule).into()).collect();
        rules.push("MATCH,GLOBAL".into());
    } else {
        rules.splice(0..0, PRIVATE_RULES.iter().map(|rule| (*rule).into()));
        rules.insert(0, "DOMAIN,taige.us,DIRECT".into());
        rules.insert(0, "DOMAIN,app.capybarahub.fyi,DIRECT".into());
        rules.insert(0, "DOMAIN,capybarahub.fyi,DIRECT".into());
        rules.insert(0, "DOMAIN,capybarago.uk,DIRECT".into());
        for rule in settings.rules.iter().rev() {
            rules.insert(0, rule.line().into());
        }
    }
    serde_yaml::to_string(&output).map_err(|_| "无法生成本地配置".into())
}
impl Engine {
    pub async fn routes(&self) -> Result<Vec<Route>, String> {
        self.control.routes(self.settings.mode).await
    }
    pub async fn start(
        dir: &Path,
        binary: PathBuf,
        content: &str,
        settings: &RoutingSettings,
    ) -> Result<Self, String> {
        Self::start_selected(dir, binary, content, settings, false, &[])
            .await
            .map_err(|error| error.message)
    }
    pub async fn start_selected(
        dir: &Path,
        binary: PathBuf,
        content: &str,
        settings: &RoutingSettings,
        tun: bool,
        selection: &[Route],
    ) -> Result<Self, Fault> {
        let port = port()?;
        let api = port_fn(port)?;
        let secret = uuid::Uuid::new_v4().to_string();
        let config = runtime_config(content, port, api, &secret, settings, tun)?;
        let config = selected_config(&config, selection)?;
        #[cfg(all(windows, test))]
        let config = if tun {
            // The native smoke test needs the retry warnings that precede a final Wintun error.
            let mut yaml: serde_yaml::Value =
                serde_yaml::from_str(&config).map_err(|_| "本地配置无效")?;
            yaml["log-level"] = "warning".into();
            serde_yaml::to_string(&yaml).map_err(|_| "无法生成本地配置")?
        } else {
            config
        };
        private_write(&dir.join("runtime.yaml"), config.as_bytes())?;
        let launch = Launch {
            tun,
            dir: dir.into(),
            binary,
            port,
            api,
            secret: secret.clone(),
        };
        let (mut worker, stdout) = WorkerHandle::spawn(&launch).inspect_err(|_| {
            let _ = std::fs::remove_file(dir.join("runtime.yaml"));
        })?;
        let result = tauri::async_runtime::spawn_blocking(move || worker::read_ready(stdout))
            .await
            .map_err(|_| Fault::local("连接进程异常"))
            .and_then(|reply| reply);
        if let Err(error) = result {
            let _ = worker.stop();
            return Err(error);
        }
        let mut engine = Self {
            tun,
            worker,
            control: Controller { port, api, secret },
            content: content.to_owned(),
            settings: settings.clone(),
        };
        if let Err(error) = engine.control.confirm_routing(content, settings).await {
            let _ = engine.stop();
            return Err(error.into());
        }
        Ok(engine)
    }
    pub async fn checkpoint(&self) -> Result<(String, RoutingSettings, Vec<Route>), String> {
        Ok((
            self.content.clone(),
            self.settings.clone(),
            self.control.all_routes().await?,
        ))
    }
    pub async fn selection_for_mode(
        &self,
        settings: &mut RoutingSettings,
        rule_group: Option<&str>,
    ) -> Result<Vec<Route>, String> {
        let data = self
            .control
            .call(reqwest::Method::GET, "/proxies", None)
            .await?;
        mode_selection(
            &data,
            self.settings.mode,
            settings,
            rule_group,
            &global_targets(&self.content)?,
        )
    }
    pub async fn reload(
        &mut self,
        content: &str,
        settings: &RoutingSettings,
        selection: Option<&[Route]>,
    ) -> Result<(), String> {
        // Compose and validate before touching the running core. Roll back even on an ambiguous timeout.
        let config = runtime_config(
            content,
            self.port,
            self.api,
            &self.secret,
            settings,
            self.tun,
        )?;
        let selected = self.control.all_routes().await?;
        if let Err(error) = self
            .control
            .apply_config(&config, content, settings, selection.unwrap_or(&selected))
            .await
        {
            let old = runtime_config(
                &self.content,
                self.port,
                self.api,
                &self.secret,
                &self.settings,
                self.tun,
            )?;
            if self
                .control
                .apply_config(&old, &self.content, &self.settings, &selected)
                .await
                .is_err()
            {
                let _ = self.stop();
                return Err("分流更新失败，旧配置恢复失败，连接组件已停止，请重新连接".into());
            }
            return Err(error);
        }
        self.content = content.to_owned();
        self.settings = settings.clone();
        Ok(())
    }
    pub fn content(&self) -> &str {
        &self.content
    }
    pub fn remember_global_target(&mut self, target: String) {
        self.settings.global_target = Some(target);
    }
    pub fn alive(&mut self) -> bool {
        self.worker.alive()
    }
    pub fn stop(&mut self) -> Result<(), String> {
        self.worker.stop()
    }
}
impl Controller {
    async fn wait_ready<F>(
        &self,
        expected: &ExpectedConfig,
        timeout: Duration,
        mut check_lifecycle: F,
        #[cfg(test)] trace: &mut startup_diagnostics::ProbeTrace,
    ) -> Result<(), Fault>
    where
        F: FnMut() -> Result<(), Fault>,
    {
        let period = Duration::from_millis(200);
        let poll = async {
            let client = account::http()?;
            loop {
                #[cfg(test)]
                trace.begin();
                let attempt = tokio::time::timeout(
                    Duration::from_secs(2),
                    self.probe_ready(
                        &client,
                        expected,
                        #[cfg(test)]
                        trace,
                    ),
                )
                .await;
                #[cfg(test)]
                trace.finish(attempt.is_err());
                if let Ok(result) = attempt {
                    if result? {
                        return Ok(());
                    }
                }
                tokio::time::sleep(period).await;
            }
        };
        let deadline = tokio::time::timeout(timeout, poll);
        // A slow HTTP body must not delay a stop request or a classified listener error.
        let mut ticks = tokio::time::interval(period);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        tokio::pin!(deadline);
        loop {
            tokio::select! {
                biased;
                _ = ticks.tick() => check_lifecycle()?,
                result = &mut deadline => {
                    check_lifecycle()?;
                    return result.unwrap_or_else(|_| Err(if expected.require_tun {
                        TunFaultKind::StartupTimeout.fault()
                    } else {
                        Fault::local("内核配置加载超时，请检查线路配置或安全软件")
                    }));
                }
            }
        }
    }
    async fn probe_ready(
        &self,
        client: &reqwest::Client,
        expected: &ExpectedConfig,
        #[cfg(test)] trace: &mut startup_diagnostics::ProbeTrace,
    ) -> Result<bool, String> {
        // Check each response before fetching the next one. Wintun can still be starting
        // while the controller and mixed port already accept loopback connections.
        type Check = fn(&ExpectedConfig, &Value) -> Option<&'static str>;
        let checks: [(&str, Check); 3] = [
            ("/configs", ExpectedConfig::general_mismatch),
            ("/proxies", ExpectedConfig::proxies_mismatch),
            ("/rules", ExpectedConfig::rules_mismatch),
        ];
        for (path, mismatch) in checks {
            #[cfg(test)]
            trace.at(path, "await_headers");
            let response = match client
                .get(format!("http://127.0.0.1:{}{path}", self.api))
                .bearer_auth(&self.secret)
                .send()
                .await
            {
                Ok(response) => response,
                Err(_error) => {
                    #[cfg(test)]
                    trace.at(
                        path,
                        if _error.is_connect() {
                            "api_unreachable"
                        } else {
                            "api_request_error"
                        },
                    );
                    return Ok(false);
                }
            };
            #[cfg(test)]
            trace.response(response.status());
            if matches!(
                response.status(),
                reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN
            ) {
                return Err("本地连接组件鉴权失败，请重新启动客户端".to_owned());
            }
            if !response.status().is_success() {
                return Ok(false);
            }
            let value = match response.json::<Value>().await {
                Ok(value) => value,
                Err(_) => {
                    #[cfg(test)]
                    trace.at(path, "invalid_response_body");
                    return Ok(false);
                }
            };
            if let Some(_reason) = mismatch(expected, &value) {
                #[cfg(test)]
                trace.at(path, _reason);
                return Ok(false);
            }
        }
        // GetPorts normally reflects an active listener; also reject a socket closed after
        // a partial listener setup failure. This probe does not change the system proxy.
        #[cfg(test)]
        trace.at("mixed_port", "connect");
        let connected =
            tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, expected.port))
                .await
                .is_ok();
        #[cfg(test)]
        trace.at(
            "mixed_port",
            if connected {
                "ready"
            } else {
                "mixed_port_connect_err"
            },
        );
        Ok(connected)
    }
    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, String> {
        let mut request = account::http()?
            .request(method, format!("http://127.0.0.1:{}{path}", self.api))
            .bearer_auth(&self.secret)
            .timeout(Duration::from_secs(3));
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|_| "本地连接组件没有响应")?
            .error_for_status()
            .map_err(|_| "本地连接操作失败")?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        response.json().await.map_err(|_| "本地连接响应无效".into())
    }
    async fn apply_config(
        &self,
        config: &str,
        content: &str,
        settings: &RoutingSettings,
        selected: &[Route],
    ) -> Result<(), String> {
        let config = selected_config(config, selected)?;
        self.call(
            reqwest::Method::PUT,
            "/configs?force=true",
            Some(json!({"payload": config})),
        )
        .await?;
        let expected_tun = serde_yaml::from_str::<serde_yaml::Value>(&config)
            .map_err(|_| "本地配置无效")?["tun"]["enable"]
            .as_bool()
            == Some(true);
        self.verify_tun(expected_tun).await?;
        let available = self.all_routes().await?;
        for route in selected {
            if route.group != "GLOBAL"
                && available
                    .iter()
                    .any(|r| r.group == route.group && r.choices.contains(&route.selected))
            {
                self.select(&route.group, &route.selected).await?;
            }
        }
        let confirmed = self.all_routes().await?;
        for route in selected {
            if route.group != "GLOBAL"
                && available
                    .iter()
                    .any(|r| r.group == route.group && r.choices.contains(&route.selected))
                && !confirmed
                    .iter()
                    .any(|r| r.group == route.group && r.selected == route.selected)
            {
                return Err("分流组节点未能生效".into());
            }
        }
        self.confirm_routing(content, settings).await
    }
    async fn verify_tun(&self, enabled: bool) -> Result<(), String> {
        let current = self.call(reqwest::Method::GET, "/configs", None).await?;
        if current["tun"]["enable"].as_bool() != Some(enabled) {
            return Err(crate::tun::permission_hint().into());
        }
        Ok(())
    }
    async fn confirm_routing(
        &self,
        content: &str,
        settings: &RoutingSettings,
    ) -> Result<(), String> {
        // Mihomo's built-in GLOBAL selector starts at DIRECT. Always select a real subscription target.
        let targets = global_targets(content)?;
        if let Some(target) = settings.global_target.as_ref().or_else(|| targets.first()) {
            self.select("GLOBAL", target).await?;
            let routes = self.all_routes().await?;
            if !routes
                .iter()
                .any(|r| r.group == "GLOBAL" && &r.selected == target)
            {
                return Err("全局代理目标未能生效".into());
            }
        } else if settings.mode == RoutingMode::Global {
            return Err("当前没有可用的全局代理节点".into());
        }
        // Rule and public-global share the core's rule mode. Confirm the generated rule
        // count and complete proxy contract too, so mode alone cannot accept a stale reload.
        let expected = ExpectedConfig::from_yaml(&sanitize_routing(
            content,
            self.port,
            self.api,
            &self.secret,
            settings,
        )?)?;
        let config = self.call(reqwest::Method::GET, "/configs", None).await?;
        let proxies = self.call(reqwest::Method::GET, "/proxies", None).await?;
        let rules = self.call(reqwest::Method::GET, "/rules", None).await?;
        if !expected.matches(&config, &proxies, &rules) {
            return Err("分流配置未能生效".into());
        }
        Ok(())
    }
    pub async fn all_routes(&self) -> Result<Vec<Route>, String> {
        let data = self.call(reqwest::Method::GET, "/proxies", None).await?;
        selector_routes(&data)
    }
    async fn routes(&self, mode: RoutingMode) -> Result<Vec<Route>, String> {
        let config = self.call(reqwest::Method::GET, "/configs", None).await?;
        if config["mode"].as_str() != Some(core_mode(mode)) {
            return Err("分流模式未能生效".into());
        }
        let global = mode == RoutingMode::Global;
        if mode == RoutingMode::Direct {
            return Ok(vec![]);
        }
        let mut routes: Vec<Route> = self
            .all_routes()
            .await?
            .into_iter()
            .filter(|r| (r.group == "GLOBAL") == global)
            .collect();
        if global {
            for route in &mut routes {
                route
                    .choices
                    .retain(|name| name != "DIRECT" && name != "REJECT" && name != "GLOBAL");
            }
        }
        Ok(routes)
    }
    pub async fn select(&self, group: &str, name: &str) -> Result<(), String> {
        let mut url = reqwest::Url::parse("http://localhost").map_err(|_| "地址无效")?;
        url.path_segments_mut().map_err(|_| "地址无效")?.push(group);
        let encoded = url.path();
        self.call(
            reqwest::Method::PUT,
            &format!("/proxies{encoded}"),
            Some(json!({"name":name})),
        )
        .await?;
        Ok(())
    }
    pub async fn delay(&self, name: &str) -> Result<u64, String> {
        // A fixed fragment isolates the core's per-URL history from background health
        // checks. HTTP does not send the fragment to the target.
        self.delay_at(name, "https://www.gstatic.com/generate_204#capybara-home")
            .await
    }
    async fn delay_at(&self, name: &str, target: &str) -> Result<u64, String> {
        const DEADLINE: Duration = Duration::from_secs(12);
        let mut proxy = reqwest::Url::parse(&format!("http://127.0.0.1:{}", self.api))
            .map_err(|_| "测速地址无效")?;
        proxy
            .path_segments_mut()
            .map_err(|_| "测速地址无效")?
            .extend(["proxies", name]);
        let mut url = proxy.clone();
        url.path_segments_mut()
            .map_err(|_| "测速地址无效")?
            .push("delay");
        url.query_pairs_mut()
            .append_pair("url", target)
            .append_pair("timeout", &DEADLINE.as_millis().to_string())
            .append_pair("expected", "204");
        let response = account::http()?
            .get(url)
            .bearer_auth(&self.secret)
            .timeout(DEADLINE + Duration::from_secs(1))
            .send()
            .await
            .map_err(|_| "本地检测无响应")?;
        match response.status() {
            reqwest::StatusCode::OK => {}
            reqwest::StatusCode::GATEWAY_TIMEOUT => return Err("超时（12 秒）".into()),
            reqwest::StatusCode::SERVICE_UNAVAILABLE => return Err("本次不可达".into()),
            _ => return Err("本地检测失败".into()),
        }
        let data: Value = response.json().await.map_err(|_| "测速响应无效")?;
        let delay = data["delay"]
            .as_u64()
            .filter(|v| *v > 0)
            .ok_or("测速响应无效")?;

        // Mihomo also returns a positive delay for unexpected HTTP statuses. Only
        // the per-URL history records whether the expected status was satisfied.
        let state = self.call(reqwest::Method::GET, proxy.path(), None).await?;
        let sample = &state["extra"][target];
        if sample["alive"] == false {
            return Err("检测目标未返回 204".into());
        }
        if sample["alive"] != true
            || sample["history"]
                .as_array()
                .and_then(|items| items.last())
                .and_then(|last| last["delay"].as_u64())
                != Some(delay)
        {
            return Err("测速响应无效".into());
        }
        Ok(delay)
    }
    pub fn probe_client(&self) -> Result<reqwest::Client, String> {
        let proxy = reqwest::Proxy::all(format!("http://127.0.0.1:{}", self.port))
            .map_err(|_| "检测代理地址无效")?;
        reqwest::Client::builder()
            .no_proxy()
            .proxy(proxy)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(|_| "无法初始化连接检测".into())
    }
    pub async fn check_path(&self, tun: bool) -> Result<(), String> {
        let client = if tun {
            self.verify_tun(true).await?;
            account::http()?
        } else {
            self.probe_client()?
        };
        let response = client
            .get("https://www.gstatic.com/generate_204")
            .timeout(Duration::from_secs(12))
            .send()
            .await
            .map_err(|_| "线路暂时无法访问检测站点，可切换线路或重试")?;
        if response.status() != reqwest::StatusCode::NO_CONTENT {
            return Err("线路连通检测未通过，可切换线路或重试".into());
        }
        Ok(())
    }
}
fn selector_routes(data: &Value) -> Result<Vec<Route>, String> {
    let map = data["proxies"].as_object().ok_or("线路数据无效")?;
    Ok(map
        .iter()
        .filter(|(_, v)| v["type"] == "Selector")
        .map(|(name, v)| Route {
            group: name.clone(),
            selected: v["now"].as_str().unwrap_or("").into(),
            choices: v["all"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect())
}

fn resolved_node(data: &Value, name: &str, targets: &[String]) -> Option<String> {
    let mut name = name;
    let mut seen = std::collections::BTreeSet::new();
    while seen.insert(name) {
        if targets.iter().any(|target| target == name) {
            return Some(name.to_owned());
        }
        name = data["proxies"][name]["now"].as_str()?;
    }
    None
}

fn mode_selection(
    data: &Value,
    previous: RoutingMode,
    settings: &mut RoutingSettings,
    rule_group: Option<&str>,
    targets: &[String],
) -> Result<Vec<Route>, String> {
    let mut routes = selector_routes(data)?;
    if previous == settings.mode || previous == RoutingMode::Direct {
        return Ok(routes);
    }
    // Home uses the first rule selector when no explicit group is selected (or it was removed).
    let index = rule_group
        .and_then(|group| {
            routes
                .iter()
                .position(|r| r.group == group && r.group != "GLOBAL")
        })
        .or_else(|| routes.iter().position(|r| r.group != "GLOBAL"));
    let Some(index) = index else {
        return Ok(routes);
    };
    if previous == RoutingMode::Rule {
        if let Some(target) = resolved_node(data, &routes[index].selected, targets) {
            settings.global_target = Some(target);
        }
    } else if let Some(target) = resolved_node(data, "GLOBAL", targets) {
        // Keep an automatic/nested choice if it already resolves to this node.
        if resolved_node(data, &routes[index].selected, targets).as_ref() != Some(&target) {
            if !routes[index].choices.contains(&target) {
                return Err("当前分流组不包含已选节点，请先在全局模式选择该组支持的节点".into());
            }
            routes[index].selected = target.clone();
        }
        settings.global_target = Some(target);
    }
    Ok(routes)
}

fn selected_config(config: &str, selected: &[Route]) -> Result<String, String> {
    let mut data: serde_yaml::Value =
        serde_yaml::from_str(config).map_err(|_| "本地分流配置无效")?;
    if let Some(groups) = data
        .get_mut("proxy-groups")
        .and_then(|v| v.as_sequence_mut())
    {
        for group in groups {
            let Some(name) = group.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            if name == "GLOBAL" || group.get("type").and_then(|v| v.as_str()) != Some("select") {
                continue;
            }
            let Some(route) = selected.iter().find(|route| route.group == name) else {
                continue;
            };
            if let Some(choices) = group.get_mut("proxies").and_then(|v| v.as_sequence_mut()) {
                if let Some(index) = choices
                    .iter()
                    .position(|v| v.as_str() == Some(&route.selected))
                {
                    let current = choices.remove(index);
                    choices.insert(0, current);
                }
            }
        }
    }
    serde_yaml::to_string(&data).map_err(|_| "无法保留已选节点".into())
}
fn port_fn(other: u16) -> Result<u16, String> {
    for _ in 0..10 {
        let p = port()?;
        if p != other {
            return Ok(p);
        }
    }
    Err("无法分配内核端口".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) struct TempDir(pub(super) PathBuf);
    impl TempDir {
        pub(super) fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("capybara-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    pub(super) struct ReadinessServer {
        pub(super) api: u16,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        thread: Option<std::thread::JoinHandle<Result<(), String>>>,
    }
    impl ReadinessServer {
        pub(super) fn finish(mut self) -> Result<(), String> {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            self.thread
                .take()
                .unwrap()
                .join()
                .map_err(|_| "模拟控制器断言失败".to_owned())?
        }
    }
    impl Drop for ReadinessServer {
        fn drop(&mut self) {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(thread) = self.thread.take() {
                // Tests explicitly call finish on success. Cleanup must not panic again while a
                // client assertion is already unwinding and hide the original test failure.
                let _ = thread.join();
            }
        }
    }
    pub(super) fn read_headers(
        socket: &mut std::net::TcpStream,
        stop: &std::sync::atomic::AtomicBool,
    ) -> std::io::Result<Option<String>> {
        use std::io::Read;
        // Winsock accepted sockets retain the listener's nonblocking mode. Explicitly
        // restore blocking reads so the bounded read timeout applies on every platform.
        socket.set_nonblocking(false)?;
        let started = Instant::now();
        let mut request = Vec::new();
        while started.elapsed() < Duration::from_secs(2)
            && !stop.load(std::sync::atomic::Ordering::SeqCst)
        {
            socket.set_read_timeout(Some(Duration::from_millis(100)))?;
            let mut chunk = [0; 1024];
            match socket.read(&mut chunk) {
                Ok(0) => return Ok(None), // The deadline may cancel a connection before headers arrive.
                Ok(size) => {
                    request.extend_from_slice(&chunk[..size]);
                    if request.len() > 16 * 1024 {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "请求头过大",
                        ));
                    }
                    if request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                        return String::from_utf8(request).map(Some).map_err(|_| {
                            std::io::Error::new(std::io::ErrorKind::InvalidData, "请求头不是UTF-8")
                        });
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::Interrupted
                            | std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                    ) =>
                {
                    return Ok(None)
                }
                Err(error) => return Err(error),
            }
        }
        Ok(None)
    }
    pub(super) fn readiness_server<F>(response: F) -> ReadinessServer
    where
        F: Fn(&str, &str) -> (u16, Value) + Send + 'static,
    {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = stop.clone();
        let thread = std::thread::spawn(move || {
            while !done.load(std::sync::atomic::Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut socket, _)) => {
                        let Some(request) =
                            read_headers(&mut socket, &done).map_err(|error| error.to_string())?
                        else {
                            continue;
                        };
                        let path = request
                            .split_whitespace()
                            .nth(1)
                            .ok_or("模拟请求缺少路径")?;
                        let (status, data) = response(path, &request);
                        let body = data.to_string();
                        // A timed-out readiness request can legitimately close before the response.
                        let _ = write!(socket, "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(error) => return Err(error.to_string()),
                }
            }
            Ok(())
        });
        ReadinessServer {
            api,
            stop,
            thread: Some(thread),
        }
    }
    const STARTUP_SOURCE: &str = "proxies: [{name: one, type: direct}]\nproxy-groups: [{name: group, type: select, proxies: [one]}]\nrules: ['MATCH,group']";
    fn startup_fixture(port: u16) -> (ExpectedConfig, Value, Value, Value) {
        let config = sanitize(STARTUP_SOURCE, port, 19091, "private").unwrap();
        let expected = ExpectedConfig::from_yaml(&config).unwrap();
        let rules = json!({"rules": vec![json!({}); expected.rule_count]});
        (
            expected,
            json!({"mode":"rule", "mixed-port":port}),
            json!({"proxies":{"one":{"type":"Direct"},"group":{"type":"Selector"},"GLOBAL":{"type":"Selector","now":"one","all":["one"]}}}),
            rules,
        )
    }
    #[test]
    fn http_fixture_reads_complete_headers_from_an_initially_nonblocking_socket() {
        use std::io::Read;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (accepted, ready) = std::sync::mpsc::channel();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket.set_nonblocking(true).unwrap();
            accepted.send(()).unwrap();
            let request = read_headers(&mut socket, &std::sync::atomic::AtomicBool::new(false))
                .unwrap()
                .expect("complete request headers");
            assert!(request.ends_with("Host: localhost\r\n\r\n"));
            socket
                .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
                .unwrap();
        });
        let mut socket = std::net::TcpStream::connect(address).unwrap();
        ready.recv_timeout(Duration::from_secs(2)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        socket.write_all(b"GET /routing-test HTTP/1.1\r\n").unwrap();
        let mut buffer = [0; 256];
        let pending = socket.read(&mut buffer).unwrap_err();
        assert!(matches!(
            pending.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ));
        socket.write_all(b"Host: localhost\r\n\r\n").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 204 No Content\r\n"));
        server.join().unwrap();
    }
    #[test]
    fn readiness_server_waits_for_split_headers_and_discards_cancelled_requests() {
        use std::io::Read;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let received = calls.clone();
        let server = readiness_server(move |path, request| {
            assert_eq!(path, "/configs");
            assert!(request
                .to_lowercase()
                .contains("authorization: bearer private\r\n"));
            received.fetch_add(1, Ordering::SeqCst);
            (200, json!({"ready":true}))
        });
        // A client may cancel both before sending and in the middle of an HTTP header.
        drop(std::net::TcpStream::connect(("127.0.0.1", server.api)).unwrap());
        let mut cancelled = std::net::TcpStream::connect(("127.0.0.1", server.api)).unwrap();
        cancelled
            .write_all(b"GET /configs HTTP/1.1\r\nAuthor")
            .unwrap();
        drop(cancelled);
        let mut socket = std::net::TcpStream::connect(("127.0.0.1", server.api)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        for fragment in [
            b"GET /configs HTTP/1.1\r\nAuthor".as_slice(),
            b"ization: Bearer ",
            b"private\r\nHost: localhost\r\n",
        ] {
            socket.write_all(fragment).unwrap();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        socket.write_all(b"\r\n").unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 200"));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        server.finish().unwrap();
    }
    #[test]
    fn startup_requires_mode_nodes_global_selection_and_rules_to_match() {
        let (expected, general, proxies, rules) = startup_fixture(12345);
        assert!(expected.matches(&general, &proxies, &rules));
        assert!(!expected.matches(
            &json!({"mode":"global", "mixed-port":12345}),
            &proxies,
            &rules
        ));
        assert!(!expected.matches(&json!({"mode":"rule", "mixed-port":0}), &proxies, &rules));
        for target in ["one", "group", "GLOBAL"] {
            let mut missing = proxies.clone();
            missing["proxies"].as_object_mut().unwrap().remove(target);
            assert!(!expected.matches(&general, &missing, &rules));
        }
        let mut wrong_global = proxies.clone();
        wrong_global["proxies"]["GLOBAL"]["now"] = json!("DIRECT");
        assert!(!expected.matches(&general, &wrong_global, &rules));
        assert!(!expected.matches(&general, &proxies, &json!({"rules":[]})));
    }
    #[tokio::test]
    async fn startup_waits_for_configuration_after_controller_accepts_requests() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let mixed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (expected, general, proxies, rules) =
            startup_fixture(mixed.local_addr().unwrap().port());
        let attempts = std::sync::Arc::new(AtomicUsize::new(0));
        let probes = attempts.clone();
        let server = readiness_server(move |path, request| {
            assert!(request
                .to_lowercase()
                .contains("authorization: bearer private"));
            (
                200,
                match path {
                    "/configs" => general.clone(),
                    "/proxies" => {
                        if probes.fetch_add(1, Ordering::SeqCst) < 2 {
                            json!({"proxies":{}})
                        } else {
                            proxies.clone()
                        }
                    }
                    "/rules" => rules.clone(),
                    "/version" => json!({"version":"already-listening"}),
                    _ => panic!("unexpected readiness endpoint"),
                },
            )
        });
        let controller = Controller {
            port: expected.port,
            api: server.api,
            secret: "private".into(),
        };
        controller
            .wait_test_ready(&expected, Duration::from_secs(10), || Ok(()))
            .await
            .unwrap();
        assert!(attempts.load(Ordering::SeqCst) >= 3);
        server.finish().unwrap();
    }

    #[tokio::test]
    async fn slow_healthy_probe_finishes_all_three_requests_in_one_attempt() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };
        let mixed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (mut expected, mut general, proxies, rules) =
            startup_fixture(mixed.local_addr().unwrap().port());
        expected.require_tun = true;
        general["tun"] = json!({"enable":true});
        let requests = Arc::new(AtomicUsize::new(0));
        let count = requests.clone();
        let server = readiness_server(move |path, _| {
            count.fetch_add(1, Ordering::Relaxed);
            // Each response fits the former 800 ms budget, but the full probe doesn't.
            std::thread::sleep(Duration::from_millis(310));
            (
                200,
                match path {
                    "/configs" => general.clone(),
                    "/proxies" => proxies.clone(),
                    "/rules" => rules.clone(),
                    _ => panic!("unexpected readiness endpoint"),
                },
            )
        });
        let controller = Controller {
            port: expected.port,
            api: server.api,
            secret: "private".into(),
        };
        controller
            .wait_test_ready(&expected, Duration::from_secs(5), || Ok(()))
            .await
            .unwrap();
        assert_eq!(requests.load(Ordering::Relaxed), 3);
        server.finish().unwrap();
    }

    #[tokio::test]
    async fn readiness_recovers_when_a_reused_loopback_connection_stops_answering() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        use tokio::net::{TcpListener, TcpStream};
        async fn reply(conn: &mut BufReader<TcpStream>, path: &str, body: Option<&Value>) {
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert!(conn.read_line(&mut headers).await.unwrap() > 0);
            }
            assert_eq!(headers.split_whitespace().nth(1), Some(path));
            // None deliberately announces a byte that never arrives on this open socket.
            let body = body.map(Value::to_string).unwrap_or_default();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                body.len().max(1)
            );
            conn.get_mut().write_all(response.as_bytes()).await.unwrap();
        }

        let mixed = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (expected, general, proxies, rules) =
            startup_fixture(mixed.local_addr().unwrap().port());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let controller = Controller {
            port: expected.port,
            api: listener.local_addr().unwrap().port(),
            secret: "private".into(),
        };
        let server = async {
            let mut stale = BufReader::new(listener.accept().await.unwrap().0);
            reply(&mut stale, "/configs", Some(&general)).await;
            reply(&mut stale, "/proxies", None).await;
            let mut fresh = BufReader::new(listener.accept().await.unwrap().0);
            for (path, body) in [
                ("/configs", &general),
                ("/proxies", &proxies),
                ("/rules", &rules),
            ] {
                reply(&mut fresh, path, Some(body)).await;
            }
        };
        let startup = controller.wait_test_ready(&expected, Duration::from_secs(7), || Ok(()));
        tokio::time::timeout(Duration::from_secs(8), async {
            tokio::join!(server, startup).1
        })
        .await
        .unwrap()
        .unwrap();
    }

    #[tokio::test]
    async fn tun_startup_waits_until_tun_enable_becomes_true() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let mixed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = mixed.local_addr().unwrap().port();
        let (_, general, proxies, rules) = startup_fixture(port);
        let expected = ExpectedConfig::from_yaml(
            &runtime_config(
                STARTUP_SOURCE,
                port,
                19091,
                "private",
                &RoutingSettings::default(),
                true,
            )
            .unwrap(),
        )
        .unwrap();
        assert!(expected.require_tun);
        let delay = Duration::from_millis(1300);
        let start = Instant::now();
        let inactive_requests = std::sync::Arc::new(AtomicUsize::new(0));
        let counter = inactive_requests.clone();
        let server = readiness_server(move |path, _| {
            (
                200,
                match path {
                    "/configs" => {
                        let mut response = general.clone();
                        let enabled = start.elapsed() >= delay;
                        if !enabled {
                            counter.fetch_add(1, Ordering::Relaxed);
                        }
                        response["tun"] = json!({"enable":enabled});
                        response
                    }
                    "/proxies" => proxies.clone(),
                    "/rules" => rules.clone(),
                    "/proxies/GLOBAL" => json!({}),
                    _ => panic!("unexpected controller endpoint"),
                },
            )
        });
        let controller = Controller {
            port,
            api: server.api,
            secret: "private".into(),
        };
        controller
            .wait_test_ready(&expected, Duration::from_secs(5), || Ok(()))
            .await
            .unwrap();
        assert!(start.elapsed() >= delay && inactive_requests.load(Ordering::Relaxed) > 0);
        controller.verify_tun(true).await.unwrap();
        controller
            .confirm_routing(STARTUP_SOURCE, &RoutingSettings::default())
            .await
            .unwrap();
        server.finish().unwrap();
    }

    #[tokio::test]
    async fn tun_readiness_timeout_and_stalled_controller_keep_distinct_faults() {
        use std::sync::{Arc, OnceLock};
        let mixed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = mixed.local_addr().unwrap().port();
        let config = runtime_config(
            STARTUP_SOURCE,
            port,
            19091,
            "private",
            &RoutingSettings::default(),
            true,
        )
        .unwrap();
        let expected = ExpectedConfig::from_yaml(&config).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let controller = Controller {
            port,
            api: listener.local_addr().unwrap().port(),
            secret: "private".into(),
        };
        let accepted = Arc::new(OnceLock::new());
        let signal = accepted.clone();
        let stalled = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.unwrap();
            signal.set(Instant::now()).unwrap();
            std::future::pending::<()>().await;
        });
        let fault = controller
            .wait_test_ready(&expected, Duration::from_secs(3), || {
                if accepted.get().is_some() {
                    Err(TunFaultKind::PermissionDenied.fault())
                } else {
                    Ok(())
                }
            })
            .await
            .unwrap_err();
        assert_eq!(fault.code, TunFaultKind::PermissionDenied.code());
        assert!(
            accepted.get().unwrap().elapsed() < Duration::from_millis(750),
            "lifecycle check waited for the HTTP deadline"
        );
        let timeout = controller
            .wait_test_ready(&expected, Duration::from_millis(75), || Ok(()))
            .await
            .unwrap_err();
        assert_eq!(timeout.code, TunFaultKind::StartupTimeout.code());
        stalled.abort();
    }

    #[tokio::test]
    async fn startup_rejects_auth_failure_closed_listener_timeout_and_cancellation() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (expected, general, proxies, rules) =
            startup_fixture(listener.local_addr().unwrap().port());
        let denied = readiness_server(|_, _| (401, json!({})));
        let controller = Controller {
            port: expected.port,
            api: denied.api,
            secret: "wrong".into(),
        };
        assert!(controller
            .wait_test_ready(&expected, Duration::from_secs(10), || Ok(()))
            .await
            .unwrap_err()
            .message
            .contains("鉴权"));
        denied.finish().unwrap();
        let ready_but_closed = readiness_server(move |path, _| {
            (
                200,
                match path {
                    "/configs" => general.clone(),
                    "/proxies" => proxies.clone(),
                    _ => rules.clone(),
                },
            )
        });
        drop(listener);
        let controller = Controller {
            api: ready_but_closed.api,
            ..controller
        };
        assert!(controller
            .wait_test_ready(&expected, Duration::from_millis(250), || Ok(()))
            .await
            .unwrap_err()
            .message
            .contains("超时"));
        assert_eq!(
            controller
                .wait_test_ready(&expected, Duration::from_secs(2), || Err(
                    "连接已取消".into()
                ))
                .await
                .unwrap_err()
                .message,
            "连接已取消"
        );
        ready_but_closed.finish().unwrap();
    }
    #[test]
    fn config_cannot_open_network_listeners_or_tun() {
        let raw="proxies:\n  - { name: one, type: ss, server: example.com, port: 443, cipher: aes-128-gcm, password: x }\nproxy-groups: []\nrules: [MATCH,DIRECT]\nallow-lan: true\ntun: { enable: true }\nexternal-ui: /etc\nlisteners: [{port: 80}]\ndns: { listen: '0.0.0.0:53' }\n";
        let output = sanitize(raw, 17897, 19091, "private").unwrap();
        let data: serde_yaml::Value = serde_yaml::from_str(&output).unwrap();
        assert_eq!(data["allow-lan"], false);
        assert_eq!(data["bind-address"], "127.0.0.1");
        assert_eq!(data["tun"]["enable"], false);
        assert!(data["listeners"].is_null());
        assert!(data["external-ui"].is_null());
        assert!(data["dns"]["listen"].is_null());
        assert_eq!(data["rules"][0], "DOMAIN,capybarago.uk,DIRECT");
        assert_eq!(data["rules"][1], "DOMAIN,capybarahub.fyi,DIRECT");
        assert_eq!(data["rules"][2], "DOMAIN,app.capybarahub.fyi,DIRECT");
        assert_eq!(data["rules"][3], "DOMAIN,taige.us,DIRECT");
    }
    #[test]
    fn tun_is_owned_by_local_connection_and_keeps_the_selected_rules_and_loopback() {
        let raw = "proxies: [{name: node, type: direct}]\nproxy-groups: []\nrules: ['MATCH,node']\ntun: {enable: true, file-descriptor: 99, auto-redirect: true}\ndns: {listen: '0.0.0.0:53'}";
        let settings = RoutingSettings::default();
        for active in [false, true] {
            let config = runtime_config(raw, 1000, 1001, "s", &settings, active).unwrap();
            let doc: serde_yaml::Value = serde_yaml::from_str(&config).unwrap();
            assert_eq!(doc["tun"]["enable"], active);
            assert_eq!(doc["log-level"], if active { "error" } else { "silent" });
            assert_ne!(doc["tun"]["file-descriptor"].as_i64(), Some(99));
            assert!(doc["tun"]["auto-redirect"].is_null());
            assert!(doc["dns"]["listen"].is_null());
            assert_eq!(doc["allow-lan"], false);
            assert_eq!(
                doc["rules"].as_sequence().unwrap().last().unwrap(),
                "MATCH,node"
            );
        }
    }

    #[test]
    fn direct_dns_defaults_to_system_without_replacing_subscription_policies() {
        let raw = "proxies: [{name: one, type: direct}]\ndns: {enable: true, nameserver: [https://dns.example/dns-query], nameserver-policy: {'+.example.com': [https://special.example/dns-query]}}";
        let config: serde_yaml::Value =
            serde_yaml::from_str(&sanitize(raw, 1, 2, "x").unwrap()).unwrap();
        assert_eq!(config["dns"]["direct-nameserver"][0], "system");
        assert_eq!(
            config["dns"]["nameserver"][0],
            "https://dns.example/dns-query"
        );
        assert_eq!(
            config["dns"]["nameserver-policy"]["+.example.com"][0],
            "https://special.example/dns-query"
        );
        let explicit = raw.replace(
            "enable: true,",
            "enable: true, direct-nameserver: [192.0.2.53],",
        );
        let config: serde_yaml::Value =
            serde_yaml::from_str(&sanitize(&explicit, 1, 2, "x").unwrap()).unwrap();
        assert_eq!(config["dns"]["direct-nameserver"][0], "192.0.2.53");
        assert!(PRIVATE_RULES
            .iter()
            .all(|rule| !rule.contains("no-resolve")));
    }
    #[test]
    fn refuses_empty_and_local_key_config() {
        assert!(sanitize("proxies: []", 1, 2, "x").is_err());
        assert!(sanitize(
            "proxies: [{name: x, private-key-path: /etc/passwd}]",
            1,
            2,
            "x"
        )
        .is_err());
    }
    #[test]
    fn config_places_overrides_and_actual_global_target_before_any_fallback() {
        use crate::routing::{CustomRule, RuleKind};
        let raw = "proxies: [{name: one, type: direct}, {name: two, type: direct}]\nproxy-groups: [{name: 代理组, type: select, proxies: [DIRECT, one, two]}]\nrules: ['MATCH,DIRECT']";
        let mut settings = RoutingSettings {
            mode: RoutingMode::Global,
            global_target: Some("two".into()),
            rules: vec![CustomRule {
                kind: RuleKind::DomainSuffix,
                value: "example.com".into(),
                target: "代理组".into(),
            }],
        };
        let config = sanitize_routing(raw, 1, 2, "x", &settings).unwrap();
        let selected = selected_config(
            &config,
            &[Route {
                group: "代理组".into(),
                selected: "two".into(),
                choices: vec![],
            }],
        )
        .unwrap();
        let data: serde_yaml::Value = serde_yaml::from_str(&selected).unwrap();
        assert_eq!(data["mode"], "rule");
        assert_eq!(
            data["rules"].as_sequence().unwrap().last().unwrap(),
            "MATCH,GLOBAL"
        );
        assert_eq!(
            data["rules"].as_sequence().unwrap().len(),
            PRIVATE_RULES.len() + 1
        );
        settings.mode = RoutingMode::Rule;
        let rule_config = sanitize_routing(raw, 1, 2, "x", &settings).unwrap();
        let rule_data: serde_yaml::Value = serde_yaml::from_str(&rule_config).unwrap();
        assert_eq!(rule_data["rules"][0], "DOMAIN-SUFFIX,example.com,代理组");
        assert_eq!(rule_data["rules"][1], "DOMAIN,capybarago.uk,DIRECT");
        assert_eq!(data["proxy-groups"][0]["proxies"][0], "two");
        assert_eq!(data["proxy-groups"][1]["name"], "GLOBAL");
        assert_eq!(
            data["proxy-groups"][1]["proxies"],
            serde_yaml::to_value(vec!["two", "one"]).unwrap()
        );
        settings.global_target = Some("代理组".into());
        assert!(sanitize_routing(raw, 1, 2, "x", &settings).is_err());
    }
}

#[cfg(test)]
pub(crate) mod integration {
    use super::tests::TempDir;
    use super::*;
    #[test]
    fn mode_selection_resolves_groups_without_overwriting_unrelated_choices() {
        let mut data = json!({"proxies": {
            "GLOBAL": {"type":"Selector", "now":"one", "all":["one","two"]},
            "A": {"type":"Selector", "now":"one", "all":["one","two"]},
            "B": {"type":"Selector", "now":"auto", "all":["auto","one","two"]},
            "auto": {"type":"URLTest", "now":"two", "all":["one","two"]}
        }});
        let targets = vec!["one".into(), "two".into()];
        let mut settings = RoutingSettings {
            mode: RoutingMode::Global,
            ..Default::default()
        };
        let routes =
            mode_selection(&data, RoutingMode::Rule, &mut settings, Some("B"), &targets).unwrap();
        assert_eq!(settings.global_target.as_deref(), Some("two"));
        assert_eq!(
            routes.iter().find(|r| r.group == "A").unwrap().selected,
            "one"
        );
        assert_eq!(
            routes.iter().find(|r| r.group == "B").unwrap().selected,
            "auto"
        );
        // Switching away from GLOBAL selects its current node only in the displayed rule group.
        settings.mode = RoutingMode::Rule;
        let routes = mode_selection(
            &data,
            RoutingMode::Global,
            &mut settings,
            Some("B"),
            &targets,
        )
        .unwrap();
        assert_eq!(
            routes.iter().find(|r| r.group == "B").unwrap().selected,
            "one"
        );
        data["proxies"]["GLOBAL"]["now"] = json!("two");
        let routes = mode_selection(
            &data,
            RoutingMode::Global,
            &mut settings,
            Some("B"),
            &targets,
        )
        .unwrap();
        assert_eq!(
            routes.iter().find(|r| r.group == "B").unwrap().selected,
            "auto"
        );
        // Automatic groups remain automatic, and cycles or DIRECT are never actual proxy nodes.
        data["proxies"]["auto"]["now"] = json!("B");
        assert_eq!(resolved_node(&data, "B", &targets), None);
        assert_eq!(resolved_node(&data, "DIRECT", &targets), None);
        data["proxies"]["A"]["all"] = json!(["one"]);
        assert!(mode_selection(
            &data,
            RoutingMode::Global,
            &mut settings,
            Some("A"),
            &targets
        )
        .is_err());
        // Rule edits and return from direct mode do not reinterpret independent selectors.
        for previous in [RoutingMode::Rule, RoutingMode::Direct] {
            let routes =
                mode_selection(&data, previous, &mut settings, Some("B"), &targets).unwrap();
            assert_eq!(
                routes.iter().find(|r| r.group == "B").unwrap().selected,
                "auto"
            );
        }
    }

    struct Running(Child, PathBuf);
    impl Drop for Running {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }
    pub(crate) async fn start_test_core(raw: &str) -> (impl Drop, Controller) {
        let dir =
            std::env::temp_dir().join(format!("capybara-routing-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(format!(
                "mihomo-{}{}",
                crate::host_target(),
                if cfg!(windows) { ".exe" } else { "" }
            ));
        let port = port().unwrap();
        let api = port_fn(port).unwrap();
        let secret = uuid::Uuid::new_v4().to_string();
        let config = sanitize(raw, port, api, &secret).unwrap();
        private_write(&dir.join("config.yaml"), config.as_bytes()).unwrap();
        let mut core = Running(
            cmd(binary)
                .arg("-d")
                .arg(&dir)
                .arg("-f")
                .arg(dir.join("config.yaml"))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
            dir,
        );
        let controller = Controller { port, api, secret };
        controller
            .wait_test_ready(
                &ExpectedConfig::from_yaml(&config).unwrap(),
                Duration::from_secs(35),
                || {
                    if matches!(core.0.try_wait(), Ok(None)) {
                        Ok(())
                    } else {
                        Err("test core exited".into())
                    }
                },
            )
            .await
            .unwrap();
        (core, controller)
    }
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires a disposable host with TUN privileges"]
    fn native_tun_transports() {
        let raw = "proxies: [{name: fixture, type: socks5, server: 127.0.0.1, port: 1, udp: true}]\nproxy-groups: []\nrules: ['MATCH,fixture']";
        let config = runtime_config(raw, 1, 2, "test", &RoutingSettings::default(), true).unwrap();
        let parsed: serde_yaml::Value = serde_yaml::from_str(&config).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let binary = root.join("binaries").join(format!(
            "mihomo-{}{}",
            crate::host_target(),
            if cfg!(windows) { ".exe" } else { "" }
        ));
        let mut test = cmd(if cfg!(windows) { "python" } else { "python3" })
            .arg(root.join("../scripts/check-tun.py"))
            .arg(binary)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        serde_json::to_writer(test.stdin.take().unwrap(), &parsed).unwrap();
        assert!(test.wait().unwrap().success());
    }

    #[cfg(not(target_os = "macos"))]
    #[tokio::test]
    #[ignore = "requires a disposable host with TUN privileges"]
    async fn native_tun_transports() {
        use std::{
            io::{BufRead, BufReader, Read},
            net::{SocketAddr, TcpStream, UdpSocket},
        };
        struct Node(Child);
        impl Drop for Node {
            fn drop(&mut self) {
                drop(self.0.stdin.take());
                let _ = self.0.wait();
            }
        }
        struct ActiveTun(Option<Engine>);
        impl Drop for ActiveTun {
            fn drop(&mut self) {
                if let Some(engine) = &mut self.0 {
                    let _ = engine.stop();
                }
            }
        }
        #[derive(Deserialize)]
        struct Fixture {
            port: u16,
            token: [u8; 16],
        }

        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = TempDir::new();
        let mut node = Node(
            cmd(if cfg!(windows) { "python" } else { "python3" })
                .arg(root.join("../scripts/check-tun.py"))
                .arg("--serve-node")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut line = String::new();
        BufReader::new(node.0.stdout.take().unwrap().take(1024))
            .read_line(&mut line)
            .unwrap();
        let fixture: Fixture = serde_json::from_str(&line).unwrap();
        let raw = format!("proxies: [{{name: fixture, type: socks5, server: 127.0.0.1, port: {}, udp: true}}]\nproxy-groups: []\nrules: ['IP-CIDR,198.51.100.0/24,fixture,no-resolve', 'MATCH,DIRECT']", fixture.port);
        let binary = root.join("binaries").join(format!(
            "mihomo-{}{}",
            crate::host_target(),
            std::env::consts::EXE_SUFFIX
        ));
        let mut active = ActiveTun(Some(
            Engine::start_selected(&dir.0, binary, &raw, &RoutingSettings::default(), true, &[])
                .await
                .unwrap(),
        ));
        let target: SocketAddr = ([198, 51, 100, 39], 23456).into();
        let timeout = Duration::from_secs(8);
        {
            let mut socket = TcpStream::connect_timeout(&target, timeout).unwrap();
            socket.set_read_timeout(Some(timeout)).unwrap();
            socket.set_write_timeout(Some(timeout)).unwrap();
            socket.write_all(&fixture.token).unwrap();
            let mut reply = [0; 17];
            socket.read_exact(&mut reply).unwrap();
            assert_eq!(
                (&reply[..1], &reply[1..]),
                (b"T".as_slice(), fixture.token.as_slice())
            );
        }
        {
            let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
            socket.set_read_timeout(Some(timeout)).unwrap();
            socket.set_write_timeout(Some(timeout)).unwrap();
            socket.send_to(&fixture.token, target).unwrap();
            let mut reply = [0; 64];
            let (n, peer) = socket.recv_from(&mut reply).unwrap();
            assert_eq!((n, peer), (17, target));
            assert_eq!(
                (&reply[..1], &reply[1..n]),
                (b"U".as_slice(), fixture.token.as_slice())
            );
        }
        active.0.as_mut().unwrap().stop().unwrap();
        active.0.take();
        assert!(!dir.0.join("runtime.yaml").exists());
        #[cfg(target_os = "linux")]
        assert!(!Path::new("/sys/class/net/Capybara").exists());
    }
    #[tokio::test]
    async fn bundled_core_routes_private_domains_locally_and_public_global_to_selected_proxy() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let origin = super::tests::readiness_server(|_, _| (204, json!(null)));
        let proxy_hits = Arc::new(AtomicUsize::new(0));
        let hits = proxy_hits.clone();
        let proxy = super::tests::readiness_server(move |_, request| {
            assert!(
                request.starts_with("CONNECT "),
                "core must contact the selected HTTP proxy"
            );
            hits.fetch_add(1, Ordering::SeqCst);
            (503, json!({}))
        });
        // Controlled DNS: one private answer, one public documentation address, no external queries.
        let dns = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let dns_address = dns.local_addr().unwrap();
        let dns_task = tokio::spawn(async move {
            let mut packet = [0u8; 512];
            loop {
                let (len, peer) = dns.recv_from(&mut packet).await.unwrap();
                let mut end = 12;
                let mut labels = Vec::new();
                while packet[end] != 0 {
                    let size = packet[end] as usize;
                    labels.push(
                        String::from_utf8_lossy(&packet[end + 1..end + 1 + size]).to_string(),
                    );
                    end += size + 1;
                }
                end += 1;
                let name = labels.join(".");
                let is_a = packet[end..end + 2] == [0, 1];
                let address = match name.as_str() {
                    "office.capybara.test" => Some([127, 0, 0, 1]),
                    "public.capybara.test" => Some([192, 0, 2, 1]),
                    _ => None,
                }
                .filter(|_| is_a);
                let mut response = packet[..len].to_vec();
                response[2..4].copy_from_slice(&[0x81, 0x80]);
                response[6..12].fill(0);
                if let Some(address) = address {
                    response[7] = 1;
                    response.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 1, 0, 4]);
                    response.extend_from_slice(&address);
                }
                dns.send_to(&response, peer).await.unwrap();
            }
        });
        let raw = format!("proxies: [{{name: selected, type: http, server: 127.0.0.1, port: {}}}]\nproxy-groups: [{{name: group, type: select, proxies: [selected]}}]\nrules: ['IP-CIDR,127.0.0.0/8,DIRECT,no-resolve', 'MATCH,group']\ndns: {{enable: true, ipv6: false, enhanced-mode: redir-host, nameserver: ['{dns_address}'], direct-nameserver: ['{dns_address}']}}\n", proxy.api);
        let mut settings = RoutingSettings::default();
        let (core, controller) = start_test_core(&raw).await;
        let port = controller.port;
        let api = controller.api;
        let client = reqwest::Client::builder()
            .no_proxy()
            .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{port}")).unwrap())
            .pool_max_idle_per_host(0)
            .timeout(Duration::from_secs(4))
            .build()
            .unwrap();
        for mode in [RoutingMode::Rule, RoutingMode::Global, RoutingMode::Direct] {
            let before_hits = proxy_hits.load(Ordering::SeqCst);
            settings.mode = mode;
            let config = sanitize_routing(&raw, port, api, &controller.secret, &settings).unwrap();
            controller
                .apply_config(&config, &raw, &settings, &[])
                .await
                .unwrap();
            assert_eq!(
                client
                    .get(format!("http://office.capybara.test:{}/", origin.api))
                    .send()
                    .await
                    .unwrap()
                    .status(),
                reqwest::StatusCode::NO_CONTENT,
                "private domain in {mode:?}"
            );
            // Browser HTTPS starts with CONNECT. Verify a domain tunnel carries bytes end to end
            // without depending on external certificates or changing OS proxy/DNS settings.
            let tunnel = async {
                let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
                    .await
                    .unwrap();
                stream.write_all(format!("CONNECT office.capybara.test:{} HTTP/1.1\r\nHost: office.capybara.test:{}\r\n\r\n", origin.api, origin.api).as_bytes()).await.unwrap();
                let mut headers = Vec::new();
                while !headers.ends_with(b"\r\n\r\n") {
                    headers.push(stream.read_u8().await.unwrap());
                    assert!(headers.len() < 4096);
                }
                assert!(String::from_utf8(headers).unwrap().contains("200"));
                stream.write_all(b"GET / HTTP/1.1\r\nHost: office.capybara.test\r\nConnection: close\r\n\r\n").await.unwrap();
                let mut response = String::new();
                stream.read_to_string(&mut response).await.unwrap();
                assert!(response.starts_with("HTTP/1.1 204"));
            };
            tokio::time::timeout(Duration::from_secs(4), tunnel)
                .await
                .unwrap();
            assert_eq!(proxy_hits.load(Ordering::SeqCst), before_hits);
            if mode == RoutingMode::Global {
                let response = client.get("http://public.capybara.test:80/").send().await;
                assert!(response.map(|r| !r.status().is_success()).unwrap_or(true));
                assert!(
                    proxy_hits.load(Ordering::SeqCst) > before_hits,
                    "public global traffic must reach selected proxy"
                );
            }
        }
        // With no explicit direct resolver, localhost succeeds through system resolution even
        // though our configured general DNS deliberately has no address for it.
        let system_raw = raw.replace(&format!(", direct-nameserver: ['{dns_address}']"), "");
        let config =
            sanitize_routing(&system_raw, port, api, &controller.secret, &settings).unwrap();
        controller
            .apply_config(&config, &system_raw, &settings, &[])
            .await
            .unwrap();
        assert_eq!(
            client
                .get(format!("http://localhost:{}/", origin.api))
                .send()
                .await
                .unwrap()
                .status(),
            reqwest::StatusCode::NO_CONTENT
        );
        dns_task.abort();
        drop(core);
        origin.finish().unwrap();
        proxy.finish().unwrap();
    }
    #[tokio::test]
    async fn bundled_core_enforces_controller_auth_and_keeps_config_after_invalid_reload() {
        let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(format!(
                "mihomo-{}{}",
                crate::host_target(),
                if cfg!(windows) { ".exe" } else { "" }
            ));
        assert!(
            binary.exists(),
            "Run npm run core:prepare before native tests"
        );
        let dir = TempDir::new();
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/geoip.metadb"),
            dir.0.join("geoip.metadb"),
        )
        .unwrap();
        let raw="proxies: [{name: 测试线路, type: direct}]\nproxy-groups: [{name: 卡皮巴拉, type: select, proxies: [测试线路]}]\nrules: ['GEOIP,CN,DIRECT', 'MATCH,卡皮巴拉']\n";
        let engine = Engine::start(&dir.0, binary.clone(), raw, &RoutingSettings::default())
            .await
            .unwrap();
        let controller = (*engine).clone();
        let Controller {
            port,
            api,
            ref secret,
        } = controller;
        let secret = secret.clone();
        let config = sanitize(raw, port, api, &secret).unwrap();
        let client = account::http().unwrap();
        let base = format!("http://127.0.0.1:{api}");
        assert_eq!(
            client
                .get(format!("{base}/proxies"))
                .send()
                .await
                .unwrap()
                .status(),
            reqwest::StatusCode::UNAUTHORIZED
        );
        let before: Value = client
            .get(format!("{base}/proxies"))
            .bearer_auth(&secret)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert!(before["proxies"]["卡皮巴拉"].is_object());
        controller.select("卡皮巴拉", "测试线路").await.unwrap();
        assert!(controller.select("卡皮巴拉", "not-a-node").await.is_err());
        // Real bundled core measures a controlled HTTP target, without setting the system proxy.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for (wait, status) in [(6200, "204 No Content"), (0, "200 OK")] {
                let (mut socket, _) = listener.accept().unwrap();
                let headers = super::tests::read_headers(
                    &mut socket,
                    &std::sync::atomic::AtomicBool::new(false),
                )
                .unwrap()
                .expect("complete delay request headers");
                assert!(headers.starts_with("HEAD /generate_204 HTTP/"));
                std::thread::sleep(Duration::from_millis(wait));
                write!(socket, "HTTP/1.1 {status}\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        let target = format!("http://{address}/generate_204#capybara-home");
        let delay = controller.delay_at("测试线路", &target).await.unwrap();
        assert!((6000..=12000).contains(&delay));
        assert_eq!(
            controller.delay_at("测试线路", &target).await.unwrap_err(),
            "检测目标未返回 204"
        );
        server.join().unwrap();
        assert_eq!(
            controller.delay_at("测试线路", &target).await.unwrap_err(),
            "本次不可达"
        );
        assert_eq!(
            controller
                .delay_at("missing / %?", &target)
                .await
                .unwrap_err(),
            "本地检测失败"
        );
        // An open listener accepts TCP into its backlog but never responds to HTTP.
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let silent_url = format!("http://{}/generate_204", silent.local_addr().unwrap());
        assert_eq!(
            controller
                .delay_at("测试线路", &silent_url)
                .await
                .unwrap_err(),
            "超时（12 秒）"
        );
        assert_eq!(
            controller.routes(RoutingMode::Rule).await.unwrap()[0].selected,
            "测试线路"
        );
        assert!(!dir.0.join("proxy-recovery.json").exists());
        let response = client
            .put(format!("{base}/configs?force=true"))
            .bearer_auth(&secret)
            .json(&json!({"payload":"rules: ['MATCH,不存在的组']"}))
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());
        let after: Value = client
            .get(format!("{base}/proxies"))
            .bearer_auth(&secret)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(
            before["proxies"]["卡皮巴拉"]["now"],
            after["proxies"]["卡皮巴拉"]["now"]
        );
        let response = client
            .put(format!("{base}/configs?force=true"))
            .bearer_auth(&secret)
            .json(&json!({"payload":config}))
            .send()
            .await
            .unwrap();
        assert!(response.status().is_success());

        // End-to-end routing: use a local HTTP server and a deliberately unavailable proxy.
        // These requests go through the bundled core's mixed port, never through system settings.
        use crate::routing::{CustomRule, RuleKind};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let target = format!("http://{}/routing-test", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let finish = stop.clone();
        let server = std::thread::spawn(move || -> Result<(), String> {
            while !finish.load(std::sync::atomic::Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut socket, _)) => {
                        if super::tests::read_headers(&mut socket, &finish)
                            .map_err(|error| error.to_string())?
                            .is_none()
                        {
                            continue;
                        }
                        let _ = socket
                            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(error) => return Err(error.to_string()),
                }
            }
            Ok(())
        });
        let unavailable = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let closed_port = unavailable.local_addr().unwrap().port();
        drop(unavailable);
        let raw = format!("proxies: [{{name: 测试线路, type: direct}}, {{name: 阻断线路, type: http, server: 127.0.0.1, port: {closed_port}}}]\nproxy-groups: [{{name: 订阅组, type: select, proxies: [DIRECT, 测试线路]}}]\nrules: ['MATCH,DIRECT']\n");
        let proxy_client = reqwest::Client::builder()
            .no_proxy()
            .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{port}")).unwrap())
            // Rules apply to new connections. Never carry a proxy connection from
            // a preceding global/direct/rejected request across a configuration update.
            .pool_max_idle_per_host(0)
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let mut settings = RoutingSettings {
            mode: RoutingMode::Global,
            global_target: Some("阻断线路".into()),
            rules: vec![CustomRule {
                kind: RuleKind::IpCidr,
                value: "127.0.0.1/32".into(),
                target: "REJECT".into(),
            }],
        };
        let config = sanitize_routing(&raw, port, api, &secret, &settings).unwrap();
        // Check the immediately loaded GLOBAL choice before any select command can hide a DIRECT window.
        controller
            .call(
                reqwest::Method::PUT,
                "/configs?force=true",
                Some(json!({"payload": config})),
            )
            .await
            .unwrap();
        assert_eq!(
            controller.routes(settings.mode).await.unwrap()[0].group,
            "GLOBAL"
        );
        assert_eq!(
            controller.routes(settings.mode).await.unwrap()[0].selected,
            "阻断线路"
        );
        assert!(!controller.routes(settings.mode).await.unwrap()[0]
            .choices
            .contains(&"订阅组".into()));
        assert_eq!(
            proxy_client.get(&target).send().await.unwrap().status(),
            reqwest::StatusCode::NO_CONTENT,
            "global bypasses private targets and ignores custom rejection"
        );
        settings.mode = RoutingMode::Direct;
        let config = sanitize_routing(&raw, port, api, &secret, &settings).unwrap();
        controller
            .apply_config(&config, &raw, &settings, &[])
            .await
            .unwrap();
        assert!(controller.routes(settings.mode).await.unwrap().is_empty());
        assert_eq!(
            proxy_client.get(&target).send().await.unwrap().status(),
            reqwest::StatusCode::NO_CONTENT,
            "direct bypasses custom rejection"
        );
        settings.mode = RoutingMode::Rule;
        let config = sanitize_routing(&raw, port, api, &secret, &settings).unwrap();
        controller
            .apply_config(&config, &raw, &settings, &[])
            .await
            .unwrap();
        assert!(controller
            .routes(settings.mode)
            .await
            .unwrap()
            .iter()
            .all(|route| route.group != "GLOBAL"));
        assert!(
            proxy_client
                .get(&target)
                .send()
                .await
                .map(|r| r.status() != reqwest::StatusCode::NO_CONTENT)
                .unwrap_or(true),
            "custom rule must precede subscription MATCH,DIRECT"
        );
        settings.rules.insert(
            0,
            CustomRule {
                kind: RuleKind::IpCidr,
                value: "127.0.0.1/32".into(),
                target: "DIRECT".into(),
            },
        );
        let refreshed = raw.replace("MATCH,DIRECT", "MATCH,阻断线路");
        let config = sanitize_routing(&refreshed, port, api, &secret, &settings).unwrap();
        controller
            .apply_config(&config, &refreshed, &settings, &[])
            .await
            .unwrap();
        assert_eq!(
            proxy_client.get(&target).send().await.unwrap().status(),
            reqwest::StatusCode::NO_CONTENT,
            "first user rule remains effective after subscription refresh"
        );
        let saved = controller
            .call(reqwest::Method::GET, "/rules", None)
            .await
            .unwrap();
        assert_eq!(saved["rules"][0]["proxy"], "DIRECT");
        assert_eq!(saved["rules"][1]["proxy"], "REJECT");
        assert_eq!(
            controller
                .call(reqwest::Method::GET, "/configs", None)
                .await
                .unwrap()["mode"],
            "rule"
        );
        let mut invalid = settings.clone();
        invalid.rules[0].target = "不存在".into();
        assert!(sanitize_routing(&refreshed, port, api, &secret, &invalid).is_err());
        assert_eq!(
            controller
                .call(reqwest::Method::GET, "/rules", None)
                .await
                .unwrap(),
            saved
        );
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        server.join().unwrap().unwrap();

        // Keep the same bundled core and control channel through the Nodes transaction.
        let raw = "proxies: [{name: one, type: direct}, {name: two, type: direct}]\nproxy-groups: [{name: A, type: select, proxies: [one, two]}, {name: B, type: select, proxies: [one, two]}]\nrules: ['MATCH,B']\n";
        let mut nodes = crate::nodes::Nodes::new(&dir.0);
        nodes.engine = Some(engine);
        nodes.prepare(&dir.0, binary.clone(), raw).await.unwrap();
        let original_revision = nodes.route_revision;
        nodes.select_route("B".into(), "two".into()).await.unwrap();
        assert!(nodes.route_revision > original_revision);
        for mode in [
            RoutingMode::Global,
            RoutingMode::Rule,
            RoutingMode::Direct,
            RoutingMode::Global,
        ] {
            let mut next = nodes.routing.settings.clone();
            next.mode = mode;
            let before = nodes.route_revision;
            nodes.apply_routing_settings(next, Some("B")).await.unwrap();
            assert!(nodes.route_revision > before);
            let data = controller
                .call(reqwest::Method::GET, "/proxies", None)
                .await
                .unwrap();
            assert_eq!(data["proxies"]["GLOBAL"]["now"], "two");
            assert_eq!(data["proxies"]["B"]["now"], "two");
            assert_eq!(data["proxies"]["A"]["now"], "one");
        }
        nodes
            .select_route("GLOBAL".into(), "one".into())
            .await
            .unwrap();
        let before = std::fs::read(dir.0.join("routing.json")).unwrap();
        let mut next = nodes.routing.settings.clone();
        next.mode = RoutingMode::Rule;
        std::fs::create_dir(dir.0.join("routing.tmp")).unwrap();
        assert!(nodes
            .apply_routing_settings(next.clone(), Some("B"))
            .await
            .is_err());
        assert_eq!(std::fs::read(dir.0.join("routing.json")).unwrap(), before);
        assert_eq!(nodes.routing.settings.mode, RoutingMode::Global);
        let data = controller
            .call(reqwest::Method::GET, "/proxies", None)
            .await
            .unwrap();
        assert_eq!(data["proxies"]["GLOBAL"]["now"], "one");
        assert_eq!(
            data["proxies"]["B"]["now"], "two",
            "save failure must restore the previous rule choice"
        );
        assert_eq!(
            controller
                .call(reqwest::Method::GET, "/configs", None)
                .await
                .unwrap()["mode"],
            "rule"
        );
        std::fs::remove_dir(dir.0.join("routing.tmp")).unwrap();
        next.mode = RoutingMode::Direct;
        nodes.apply_routing_settings(next, Some("B")).await.unwrap();
        let mut next = nodes.routing.settings.clone();
        next.mode = RoutingMode::Rule;
        nodes.apply_routing_settings(next, Some("B")).await.unwrap();
        nodes.prepare(&dir.0, binary, raw).await.unwrap();
        assert_eq!(
            nodes
                .view
                .routes
                .iter()
                .find(|r| r.group == "B")
                .unwrap()
                .selected,
            "one"
        );
        assert_eq!(
            nodes
                .view
                .routes
                .iter()
                .find(|r| r.group == "A")
                .unwrap()
                .selected,
            "one"
        );
        nodes.stop().unwrap();
    }
}
