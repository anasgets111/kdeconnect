//! Decides whether a UDP identity announcement should make us dial the peer.
//!
//! Every new TCP link to a device replaces the previous one, so dialing on
//! each announcement from an already-connected peer just tears down a working
//! link and rebuilds it. A peer that announces itself every few seconds would
//! otherwise keep its connection in constant churn.

use std::{
    net::IpAddr,
    time::{Duration, Instant},
};

/// Minimum time between two dial attempts to the same device. Covers the
/// connect + TLS window before the new link is registered, and caps how often
/// we retry a peer whose handshake keeps failing.
pub(crate) const MIN_DIAL_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialDecision {
    Dial,
    /// A live link to the device already exists at the announced address.
    AlreadyConnected,
    /// We dialed this device less than `MIN_DIAL_INTERVAL` ago.
    RecentlyDialed,
}

/// `live_ip` is the peer IP of the device's current link, if any;
/// `last_attempt` is when we last dialed it.
pub(crate) fn dial_decision(
    live_ip: Option<IpAddr>,
    last_attempt: Option<Instant>,
    announced_ip: IpAddr,
    now: Instant,
) -> DialDecision {
    // A device that moved to a new address is redialed even though its old
    // link has not timed out yet: that link is almost certainly dead.
    if live_ip == Some(announced_ip) {
        return DialDecision::AlreadyConnected;
    }
    if last_attempt.is_some_and(|at| now.saturating_duration_since(at) < MIN_DIAL_INTERVAL) {
        return DialDecision::RecentlyDialed;
    }
    DialDecision::Dial
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    const A: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10));
    const B: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));

    #[test]
    fn dials_unconnected_device() {
        let now = Instant::now();
        assert_eq!(dial_decision(None, None, A, now), DialDecision::Dial);
    }

    #[test]
    fn skips_device_connected_at_same_address() {
        let now = Instant::now();
        assert_eq!(
            dial_decision(Some(A), None, A, now),
            DialDecision::AlreadyConnected
        );
    }

    #[test]
    fn redials_device_that_changed_address() {
        let now = Instant::now();
        assert_eq!(dial_decision(Some(A), None, B, now), DialDecision::Dial);
    }

    #[test]
    fn rate_limits_repeated_dials() {
        let then = Instant::now();
        let soon = then + MIN_DIAL_INTERVAL / 2;
        let later = then + MIN_DIAL_INTERVAL;
        assert_eq!(
            dial_decision(None, Some(then), A, soon),
            DialDecision::RecentlyDialed
        );
        assert_eq!(
            dial_decision(None, Some(then), A, later),
            DialDecision::Dial
        );
        // A moved device is still rate limited while a dial is in flight.
        assert_eq!(
            dial_decision(Some(A), Some(then), B, soon),
            DialDecision::RecentlyDialed
        );
    }
}
