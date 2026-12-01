//! Native watcher invalidation signal; events never authorise writes.
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
pub struct Monitor {
    _watcher: RecommendedWatcher,
    dirty: Arc<AtomicBool>,
}
impl Monitor {
    pub fn start(root: &Path) -> notify::Result<Self> {
        let dirty = Arc::new(AtomicBool::new(true));
        let signal = dirty.clone();
        let mut watcher =
            notify::recommended_watcher(move |_event: notify::Result<notify::Event>| {
                signal.store(true, Ordering::Release);
            })?;
        watcher.watch(root, RecursiveMode::Recursive)?;
        Ok(Self {
            _watcher: watcher,
            dirty,
        })
    }
    pub fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::AcqRel)
    }
}
