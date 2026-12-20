use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

static VERIFIED: OnceLock<Mutex<BTreeSet<String>>> = OnceLock::new();

thread_local! {
    static RECOMPUTE: Cell<bool> = const { Cell::new(true) };
    static ADMITTED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

pub fn without_recomputation<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            RECOMPUTE.with(|flag| flag.set(self.0));
        }
    }
    let _restore = Restore(RECOMPUTE.with(|flag| flag.replace(false)));
    f()
}

pub fn with_admitted<T>(ids: BTreeSet<String>, f: impl FnOnce() -> T) -> T {
    struct Restore(BTreeSet<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ADMITTED.with(|set| *set.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let _restore = Restore(ADMITTED.with(|set| set.replace(ids)));
    f()
}

pub fn verified_once(id: &str, check: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if !RECOMPUTE.with(Cell::get) || ADMITTED.with(|set| set.borrow().contains(id)) {
        return Ok(());
    }
    let verified = VERIFIED.get_or_init(Default::default);
    if verified.lock().is_ok_and(|set| set.contains(id)) {
        return Ok(());
    }
    check()?;
    if let Ok(mut set) = verified.lock() {
        set.insert(id.to_string());
    }
    Ok(())
}
