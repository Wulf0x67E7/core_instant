#![no_std]
use core::{
    ops::{Add, AddAssign, Sub, SubAssign},
    sync::atomic::{
        AtomicU64,
        Ordering::{AcqRel, Acquire, Relaxed},
        fence,
    },
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant {
    nanos: u64,
}
static NOW_NANOS: AtomicU64 = AtomicU64::new(0);
impl Instant {
    const fn new(nanos: u64) -> Self {
        Self { nanos }
    }

    pub fn tick_now(dur: Duration) -> Instant {
        Self::set_now(Self::new(NOW_NANOS.load(Relaxed)).checked_add(dur).unwrap())
    }
    pub fn set_now(new: Instant) -> Instant {
        let ret = NOW_NANOS
            .fetch_update(Relaxed, Relaxed, |now_nanos| {
                (now_nanos < new.nanos).then_some(new.nanos)
            })
            .map_or_else(Self::new, |_| new);
        fence(AcqRel);
        ret
    }

    pub fn zero() -> Self {
        fence(Acquire);
        Self::new(0)
    }
    pub fn now_weak() -> Self {
        Self::new(NOW_NANOS.load(Acquire))
    }
    pub fn now() -> Self {
        Self::tick_now(Duration::from_nanos(1))
    }

    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.saturating_duration_since(earlier)
    }
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        Some(Duration::from_nanos(self.nanos.checked_sub(earlier.nanos)?))
    }
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        Duration::from_nanos(self.nanos.saturating_sub(earlier.nanos))
    }
    pub fn elapsed_weak(&self) -> Duration {
        Instant::now_weak().saturating_duration_since(*self)
    }
    pub fn elapsed(&self) -> Duration {
        Instant::now().saturating_duration_since(*self)
    }

    pub fn duration_until(&self, later: Instant) -> Duration {
        later.saturating_duration_since(*self)
    }
    pub fn checked_duration_until(&self, later: Instant) -> Option<Duration> {
        later.checked_duration_since(*self)
    }
    pub fn saturating_duration_until(&self, later: Instant) -> Duration {
        later.saturating_duration_since(*self)
    }
    pub fn remaining_weak(&self) -> Duration {
        Instant::now_weak().saturating_duration_until(*self)
    }
    pub fn remaining(&self) -> Duration {
        Instant::now().saturating_duration_until(*self)
    }

    pub fn checked_add(&self, duration: Duration) -> Option<Instant> {
        Some(Self::new(
            self.nanos
                .checked_add(duration.as_nanos().try_into().ok()?)?,
        ))
    }
    pub fn checked_sub(&self, duration: Duration) -> Option<Instant> {
        Some(Self::new(
            self.nanos
                .checked_sub(duration.as_nanos().try_into().ok()?)?,
        ))
    }
}
impl Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, rhs: Duration) -> Self::Output {
        self.checked_add(rhs).unwrap()
    }
}
impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, rhs: Duration) {
        *self = self.checked_add(rhs).unwrap();
    }
}
impl Sub<Duration> for Instant {
    type Output = Instant;
    fn sub(self, rhs: Duration) -> Self::Output {
        self.checked_sub(rhs).unwrap()
    }
}
impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = self.checked_sub(rhs).unwrap();
    }
}
