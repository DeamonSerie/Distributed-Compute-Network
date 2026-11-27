//! A mutex wrapper with a poison-proof lock.
//!
//! The Zig state store guarded its hash maps with a hand-rolled spinlock and
//! locked them once per field access, which is where several of its iteration
//! bugs came from. `Lock` exists so a whole structure can be guarded in one
//! place, and recovers from poisoning instead of panicking downstream.

use std::fmt;
use std::sync::Mutex;
use std::sync::MutexGuard;

/// A mutex holding a value of type `T`.
pub struct Lock<T> {
    pub inner: Mutex<T>,
}

impl<T> Lock<T> {
    pub fn new(value: T) -> Lock<T> {
        Lock {
            inner: Mutex::new(value),
        }
    }

    /// Locks, recovering the value if another thread panicked while holding it.
    pub fn lock(&self) -> MutexGuard<'_, T> {
        match self.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    pub fn into_inner(self) -> T {
        match self.inner.into_inner() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// Replaces the guarded value and returns the previous one.
    pub fn replace(&self, value: T) -> T {
        std::mem::replace(&mut *self.lock(), value)
    }
}

impl<T: fmt::Debug> fmt::Debug for Lock<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.inner.try_lock() {
            Ok(guard) => f
                .debug_struct("Lock")
                .field("value", &*guard)
                .finish(),
            Err(_) => write!(f, "Lock(<locked>)"),
        }
    }
}

impl<T: Clone> Clone for Lock<T> {
    fn clone(&self) -> Self {
        Lock::new(self.lock().clone())
    }
}

impl<T: PartialEq> PartialEq for Lock<T> {
    fn eq(&self, other: &Self) -> bool {
        *self.lock() == *other.lock()
    }
}

impl<T: Eq> Eq for Lock<T> {}

impl<T: std::hash::Hash> std::hash::Hash for Lock<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.lock().hash(state);
    }
}

impl<T: Default> Default for Lock<T> {
    fn default() -> Self {
        Lock::new(T::default())
    }
}

#[cfg(test)]
mod tests {
    use super::Lock;

    #[test]
    fn guards_expose_the_value() {
        let lock = Lock::new(vec![1u8, 2, 3]);
        assert_eq!(lock.lock().len(), 3);
        lock.lock().push(4);
        assert_eq!(lock.lock().len(), 4);
    }

    #[test]
    fn a_panicking_holder_does_not_poison_later_readers() {
        let lock = std::sync::Arc::new(Lock::new(7u32));
        let other = std::sync::Arc::clone(&lock);
        let panicked = std::thread::spawn(move || {
            let mut guard = other.lock();
            *guard = 9;
            panic!("holder dies while holding the lock");
        })
        .join();
        assert!(panicked.is_err());
        assert_eq!(*lock.lock(), 9);
    }

    #[test]
    fn replace_returns_the_previous_value() {
        let lock = Lock::new(1u32);
        let previous = lock.replace(2);
        assert_eq!(previous, 1);
        assert_eq!(*lock.lock(), 2);
    }
}
