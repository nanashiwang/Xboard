//! In-process worker diagnostics for the native tests. Only fixed labels and numeric
//! status/timing information may reach CI, even when a fixture emits sensitive text.
use super::{Controller, ExpectedConfig};
use crate::account::Fault;
use crate::tun::TunFaultKind;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub(super) struct ProbeTrace {
    started: Instant,
    attempt: usize,
    probe_started: Instant,
    probe_elapsed: Option<Duration>,
    timed_out: bool,
    endpoint: &'static str,
    stage: &'static str,
    status: Option<u16>,
}

impl Controller {
    // Direct controller tests have no worker to report the last attempt.
    pub(super) async fn wait_test_ready<F>(
        &self,
        expected: &ExpectedConfig,
        timeout: Duration,
        check_lifecycle: F,
    ) -> Result<(), Fault>
    where
        F: FnMut() -> Result<(), Fault>,
    {
        let mut trace = ProbeTrace::new();
        self.wait_ready(expected, timeout, check_lifecycle, &mut trace)
            .await
            .inspect_err(|error| trace.report(&error.code))
    }
}

impl ProbeTrace {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            attempt: 0,
            probe_started: now,
            probe_elapsed: None,
            timed_out: false,
            endpoint: "none",
            stage: "not_started",
            status: None,
        }
    }
    pub(super) fn begin(&mut self) {
        self.attempt += 1;
        self.probe_started = Instant::now();
        self.probe_elapsed = None;
        self.timed_out = false;
    }
    pub(super) fn at(&mut self, endpoint: &'static str, stage: &'static str) {
        self.endpoint = endpoint;
        self.stage = stage;
        self.status = None;
    }
    pub(super) fn response(&mut self, status: reqwest::StatusCode) {
        self.status = Some(status.as_u16());
        self.stage = if status.is_success() {
            "await_body"
        } else {
            "http_status"
        };
    }
    pub(super) fn finish(&mut self, timed_out: bool) {
        self.probe_elapsed = Some(self.probe_started.elapsed());
        self.timed_out = timed_out;
    }
    pub(super) fn report(&self, code: &str) {
        let outcome = match (self.attempt, self.timed_out, self.probe_elapsed) {
            (0, _, _) => "not_started",
            (_, true, _) => "probe_timeout",
            (_, _, None) if code == TunFaultKind::StartupTimeout.code() => {
                "probe_timeout_at_startup_deadline"
            }
            (_, _, None) => "probe_interrupted",
            _ => "probe_completed",
        };
        let elapsed = self
            .probe_elapsed
            .unwrap_or_else(|| self.probe_started.elapsed());
        let http = self
            .status
            .map_or(String::new(), |s| format!(" http_status={s}"));
        eprintln!("[readiness] {code} total={:?} attempt={} probe={elapsed:?} {outcome} endpoint={} stage={}{http}",
            self.started.elapsed(), self.attempt, self.endpoint, self.stage);
    }
}

#[derive(Default)]
pub(super) struct CoreLogTail(VecDeque<(&'static str, &'static str)>);

impl CoreLogTail {
    const LIMIT: usize = 8;

    pub(super) fn record(&mut self, line: &str, kind: Option<TunFaultKind>) {
        if line.trim().is_empty() {
            return;
        }
        let event = if let Some(kind) = kind {
            kind.code()
        } else if line.contains("Start Tun interface timeout") {
            ["[retrying 1/3]", "[retrying 2/3]", "[retrying 3/3]"]
                .into_iter()
                .find(|s| line.contains(s))
                .unwrap_or("tun_interface_timeout")
        } else {
            [
                ("Start initial configuration", "config_start"),
                ("Initial configuration complete", "config_parsed"),
                ("Can't find MMDB", "mmdb_missing"),
                (
                    "External controller listen error",
                    "controller_listen_error",
                ),
                ("Start Mixed(http+socks) server error", "mixed_listen_error"),
                (
                    "[TUN] default interface changed",
                    "default_interface_changed",
                ),
                ("[TUN] default interface lost", "default_interface_lost"),
            ]
            .into_iter()
            .find(|(pattern, _)| line.contains(pattern))
            .map_or("other", |(_, label)| label)
        };
        let level = ["level=warning", "level=error", "level=fatal", "level=info"]
            .into_iter()
            .find(|s| line.contains(s))
            .unwrap_or("level=unknown");
        if self.0.len() == Self::LIMIT {
            self.0.pop_front();
        }
        self.0.push_back((level, event));
    }

    pub(super) fn report(&self, stream: &str) {
        eprintln!("[mihomo {stream}] recent={:?}", self.0);
    }
}

#[test]
fn log_tail_caps_both_size_and_disclosed_fields() {
    let mut tail = CoreLogTail::default();
    for _ in 0..16 {
        tail.record("level=info password=private /sensitive/path", None);
    }
    tail.record(
        "level=warning msg=\"Start Tun interface timeout: secret [retrying 2/3]\"",
        None,
    );
    tail.record(
        "level=error Start TUN listening error: secret",
        Some(TunFaultKind::ListenFailed),
    );
    assert_eq!(tail.0.len(), CoreLogTail::LIMIT);
    assert!(tail.0.iter().take(6).all(|e| *e == ("level=info", "other")));
    assert_eq!(tail.0[6], ("level=warning", "[retrying 2/3]"));
    assert_eq!(
        tail.0[7],
        ("level=error", TunFaultKind::ListenFailed.code())
    );
}
