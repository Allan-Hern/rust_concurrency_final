use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, job: WaitingTask) {
        self.q.push_back(job);
    }

    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
        let index = self.q.iter().position(|job| free.fits(job))?;
        self.q.remove(index)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

impl Solution {
    // Dispatched tasks reserve capacity immediately, including while queued for a worker.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;
        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }
        if c.cpu_reserved > c.peak_cpu {
            c.peak_cpu = c.cpu_reserved;
        }
    }

    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    pub(crate) fn should_stop(c: &Counters, waiting_empty: bool, arrivals_closed: bool) -> bool {
        waiting_empty && arrivals_closed && c.completed == c.arrived
    }

    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();
        loop {
            let result = {
                let receiver = rx.lock().expect("worker receiver mutex poisoned");
                receiver.recv()
            };
            let Ok(x) = result else {
                break;
            };

            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }
        v
    }
}
