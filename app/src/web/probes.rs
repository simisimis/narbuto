use std::sync::{Arc, RwLock};

/// Minimal in-memory readiness state for Kubernetes probes.
///
/// Probe semantics agreed for feature 003:
/// - Liveness is process-local only and must not depend on GitHub/network calls.
/// - Readiness is `Ready` only after at least one successful content sync in this
///   process lifetime.
/// - During startup, readiness is `Starting`.
/// - After becoming `Ready`, transient refresh failures do not force `Starting`
///   again (stale cache remains serviceable).
/// - `/health` compatibility is liveness-oriented (returns OK while process runs).
#[derive(Debug, Clone)]
pub struct ProbeState {
    inner: Arc<RwLock<ReadinessState>>,
}

impl Default for ProbeState {
    fn default() -> Self {
        Self::new()
    }
}

impl ProbeState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(ReadinessState::Starting)),
        }
    }

    pub fn mark_ready(&self) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = ReadinessState::Ready;
        }
    }

    #[must_use]
    pub fn readiness(&self) -> ReadinessState {
        self.inner.read().map(|state| *state).unwrap_or_default()
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.readiness().is_ready()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReadinessState {
    #[default]
    Starting,
    Ready,
}

impl ReadinessState {
    #[must_use]
    pub const fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}

#[cfg(test)]
mod tests {
    use super::{ProbeState, ReadinessState};

    #[test]
    fn starts_as_starting() {
        let state = ProbeState::new();
        assert_eq!(state.readiness(), ReadinessState::Starting);
        assert!(!state.is_ready());
    }

    #[test]
    fn becomes_ready_when_marked() {
        let state = ProbeState::new();
        state.mark_ready();
        assert_eq!(state.readiness(), ReadinessState::Ready);
        assert!(state.is_ready());
    }
}
