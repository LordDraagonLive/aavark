//! Disposable, single-threaded scheduler. Job IDs are indices, never reused.
use crate::data::Galaxy;
type Id = usize;
const SLOTS: usize = 3;

#[derive(Clone, Copy, PartialEq)]
struct Grant(Galaxy, u32);
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Waiting,
    Running,
    Closed,
}
struct Job {
    grant: Grant,
    parent: Option<Id>,
    state: State,
    steps: u8,
    reviews: u8,
    scratch: Option<String>,
}
struct Scheduler {
    active: Option<Grant>,
    jobs: Vec<Job>,
}
impl Scheduler {
    fn valid(&self, id: Id) -> bool {
        self.jobs.get(id).is_some_and(|job| {
            Some(job.grant) == self.active
                && job.state != State::Closed
                && job.parent.is_none_or(|p| {
                    self.jobs[p].state == State::Running && self.jobs[p].grant == job.grant
                })
        })
    }
    fn submit(&mut self, grant: Grant, parent: Option<Id>) -> Option<Id> {
        if self.active != Some(grant)
            || parent.is_some_and(|p| {
                !self.valid(p)
                    || self.jobs[p].state != State::Running
                    || self.jobs[p].parent.is_some()
            })
        {
            return None;
        }
        let id = self.jobs.len();
        self.jobs.push(Job {
            grant,
            parent,
            state: State::Waiting,
            steps: 0,
            reviews: 0,
            scratch: None,
        });
        Some(id)
    }
    fn dispatch(&mut self, id: Id) -> bool {
        if !self.valid(id)
            || self.jobs[id].state != State::Waiting
            || self
                .jobs
                .iter()
                .filter(|j| j.state == State::Running)
                .count()
                >= SLOTS
        {
            return false;
        }
        self.jobs[id].state = State::Running;
        true
    }
    fn running(&self, id: Id) -> bool {
        self.valid(id) && self.jobs[id].state == State::Running
    }
    fn step(&mut self, id: Id, review: bool) -> bool {
        if !self.running(id) {
            return false;
        }
        let job = &mut self.jobs[id];
        let (counter, limit) = if review {
            (&mut job.reviews, 2)
        } else {
            (&mut job.steps, 20)
        };
        if *counter >= limit {
            return false;
        }
        *counter += 1;
        true
    }
    fn write(&mut self, id: Id, value: &str) -> bool {
        if !self.running(id) {
            return false;
        }
        self.jobs[id].scratch = Some(value.into());
        true
    }
    fn read(&self, caller: Id, target: Id) -> Option<&str> {
        if caller != target || !self.running(caller) {
            return None;
        }
        self.jobs[target].scratch.as_deref()
    }
    fn close(&mut self, id: Id) {
        for (i, job) in self.jobs.iter_mut().enumerate() {
            if i == id || job.parent == Some(id) {
                job.state = State::Closed;
                job.scratch = None;
            }
        }
    }
    fn replace(&mut self, grant: Option<Grant>) {
        self.active = grant;
        for id in 0..self.jobs.len() {
            if !self.valid(id) {
                self.close(id);
            }
        }
    }
}

pub fn exercise() {
    let grant = Grant(Galaxy::Garden, 1);
    let mut s = Scheduler {
        active: Some(grant),
        jobs: Vec::new(),
    };
    let parent = s.submit(grant, None).unwrap();
    assert!(s.dispatch(parent));
    assert!(!s.dispatch(parent));
    assert!(s.submit(Grant(Galaxy::Studio, 1), Some(parent)).is_none());
    let child = s.submit(grant, Some(parent)).unwrap();
    let other = s.submit(grant, None).unwrap();
    assert!(s.dispatch(child) && s.dispatch(other));
    assert!(s.submit(grant, Some(child)).is_none());
    let fourth = s.submit(grant, Some(parent)).unwrap();
    assert!(!s.dispatch(fourth));
    assert_eq!(s.jobs[fourth].state, State::Waiting);
    s.close(other);
    assert!(s.dispatch(fourth));
    let waiting = s.submit(grant, Some(parent)).unwrap();
    assert!(!s.dispatch(waiting));
    assert!(s.write(child, "private"));
    assert_eq!(s.read(child, child), Some("private"));
    assert_eq!(s.read(fourth, child), None);
    assert_eq!(s.read(parent, child), None);
    for review in [false, true] {
        for _ in 0..if review { 2 } else { 20 } {
            assert!(s.step(child, review));
        }
        assert!(!s.step(child, review));
    }
    s.close(parent);
    for id in [parent, child, fourth, waiting] {
        assert_eq!(s.jobs[id].state, State::Closed);
        assert!(s.jobs[id].scratch.is_none());
        assert!(!s.dispatch(id) && !s.write(id, "late"));
    }
    let root = s.submit(grant, None).unwrap();
    assert!(s.dispatch(root));
    let pending = s.submit(grant, Some(root)).unwrap();
    let next = Grant(grant.0, 2);
    s.replace(Some(next));
    assert!(!s.dispatch(pending) && !s.write(root, "stale"));
    assert!(s.submit(grant, None).is_none());
    let fresh = s.submit(next, None).unwrap();
    assert!(s.dispatch(fresh));
    s.replace(None);
    assert!(!s.step(fresh, false) && s.submit(next, None).is_none());
    println!("delegation limits, scratch isolation, cancellation and revocation passed");
}

#[test]
fn check_scheduler() {
    exercise();
}
