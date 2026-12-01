use std::panic;
use std::panic::AssertUnwindSafe;
use std::sync::Mutex;

use ian_framework_rs::mutex;

#[test]
fn a_poisoned_mutex_returns_the_value_and_clears_the_poison() {
    let mutex = Mutex::new("value");
    let _ = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = mutex.lock().unwrap();
        panic!("poison");
    }));
    assert!(mutex.is_poisoned());
    {
        let guard = mutex::lock(&mutex);
        assert_eq!(*guard, "value");
    }
    assert!(!mutex.is_poisoned());
}
