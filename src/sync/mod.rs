/// Synchronization primitives for kernel
///
/// Provides:
/// - Spinlock (for short critical sections)
/// - Mutex (future: for longer critical sections)
/// - Atomic operations
///
/// # Design
///
/// We use spinlocks for kernel synchronization since:
/// - Kernel is not preemptible (initially)
/// - Critical sections are short
/// - No need for sleeping synchronization
///
/// For production: would add:
/// - Reader-Writer locks
/// - Condition variables
/// - Semaphores

use core::sync::atomic::{AtomicBool, Ordering};
use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};

/// Spinlock for mutual exclusion
pub struct Spinlock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// Safety: Spinlock is Send/Sync if T is Send/Sync
unsafe impl<T: Send> Send for Spinlock<T> {}
unsafe impl<T: Send> Sync for Spinlock<T> {}

impl<T> Spinlock<T> {
    pub const fn new(data: T) -> Self {
        Spinlock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> SpinlockGuard<'_, T> {
        // Spin until we acquire the lock
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            // While lock is held, spin (pause to reduce bus contention)
            crate::arch::cpu::pause();
        }
        
        SpinlockGuard { lock: self }
    }

    pub fn try_lock(&self) -> Option<SpinlockGuard<'_, T>> {
        if self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
        {
            Some(SpinlockGuard { lock: self })
        } else {
            None
        }
    }
}

/// Guard for locked data
pub struct SpinlockGuard<'a, T> {
    lock: &'a Spinlock<T>,
}

impl<'a, T> Deref for SpinlockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.lock.data.get() }
    }
}

impl<'a, T> DerefMut for SpinlockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<'a, T> Drop for SpinlockGuard<'a, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

/// Mutex - same as spinlock for now
pub type Mutex<T> = Spinlock<T>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinlock() {
        let lock = Spinlock::new(42);
        {
            let mut x = lock.lock();
            *x = 100;
        }
        {
            let x = lock.lock();
            assert_eq!(*x, 100);
        }
    }
}
