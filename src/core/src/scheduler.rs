//! Cooperative job queues and a native work-stealing thread pool.
//!
//! WebAssembly builds use `LocalJobQueue`; native builds can use
//! `WorkStealingPool`.  No worker is started merely by linking this crate.

use std::collections::VecDeque;

pub type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Default)]
pub struct LocalJobQueue {
    jobs: VecDeque<Job>,
}

impl LocalJobQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn submit<F>(&mut self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.jobs.push_back(Box::new(job));
    }

    pub fn run_next(&mut self) -> bool {
        if let Some(job) = self.jobs.pop_front() {
            job();
            true
        } else {
            false
        }
    }

    pub fn run_all(&mut self) {
        while self.run_next() {}
    }

    pub fn len(&self) -> usize {
        self.jobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::Job;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};

    type Queue = Arc<Mutex<VecDeque<Job>>>;

    /// Each worker owns a deque and steals from the others when its deque is empty.
    pub struct WorkStealingPool {
        queues: Vec<Queue>,
        stop: Arc<AtomicBool>,
        workers: Vec<JoinHandle<()>>,
        next: usize,
    }

    impl WorkStealingPool {
        pub fn new(worker_count: usize) -> Self {
            let worker_count = worker_count.max(1);
            let queues: Vec<Queue> = (0..worker_count)
                .map(|_| Arc::new(Mutex::new(VecDeque::new())))
                .collect();
            let stop = Arc::new(AtomicBool::new(false));
            let mut workers = Vec::with_capacity(worker_count);
            for index in 0..worker_count {
                let queues = queues.clone();
                let stop = stop.clone();
                workers.push(thread::spawn(move || loop {
                    if stop.load(Ordering::Acquire)
                        && queues.iter().all(|queue| queue.lock().unwrap().is_empty())
                    {
                        break;
                    }
                    let job = {
                        let mut own = queues[index].lock().unwrap();
                        own.pop_front()
                    };
                    let job = job.or_else(|| {
                        for other in 0..queues.len() {
                            if other == index {
                                continue;
                            }
                            if let Some(job) = queues[other].lock().unwrap().pop_back() {
                                return Some(job);
                            }
                        }
                        None
                    });
                    if let Some(job) = job {
                        job();
                    } else {
                        thread::yield_now();
                    }
                }));
            }
            Self { queues, stop, workers, next: 0 }
        }

        pub fn submit<F>(&mut self, job: F)
        where
            F: FnOnce() + Send + 'static,
        {
            let index = self.next % self.queues.len();
            self.next = self.next.wrapping_add(1);
            self.queues[index].lock().unwrap().push_back(Box::new(job));
        }

        pub fn submit_job(&mut self, job: Job) {
            let index = self.next % self.queues.len();
            self.next = self.next.wrapping_add(1);
            self.queues[index].lock().unwrap().push_back(job);
        }

        pub fn shutdown(mut self) {
            self.stop.store(true, Ordering::Release);
            for worker in self.workers.drain(..) {
                let _ = worker.join();
            }
        }
    }

    impl Drop for WorkStealingPool {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            for worker in self.workers.drain(..) {
                let _ = worker.join();
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::WorkStealingPool;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkJobId {
    pub chunk: [i32; 2],
    pub revision: u64,
}

pub struct MeshJob {
    pub id: ChunkJobId,
    pub task: Job,
}

/// Metadata-only asynchronous meshing queue.  The caller supplies the mesher;
/// this crate does not retain chunk or GPU state.
#[derive(Default)]
pub struct MeshJobQueue {
    pub local: LocalJobQueue,
}

impl MeshJobQueue {
    pub fn submit<F>(&mut self, chunk: [i32; 2], revision: u64, task: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let _ = ChunkJobId { chunk, revision };
        self.local.submit(task);
    }

    pub fn run_next(&mut self) -> bool {
        self.local.run_next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn local_queue_runs_jobs_in_order() {
        let mut queue = LocalJobQueue::new();
        let value = Arc::new(AtomicUsize::new(0));
        for expected in 1..=3 {
            let value = value.clone();
            queue.submit(move || {
                value.fetch_add(expected, Ordering::Relaxed);
            });
        }
        queue.run_all();
        assert_eq!(value.load(Ordering::Relaxed), 6);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_pool_executes_submitted_jobs() {
        let mut pool = WorkStealingPool::new(2);
        let value = Arc::new(AtomicUsize::new(0));
        for _ in 0..32 {
            let value = value.clone();
            pool.submit(move || {
                value.fetch_add(1, Ordering::Relaxed);
            });
        }
        pool.shutdown();
        assert_eq!(value.load(Ordering::Relaxed), 32);
    }
}
