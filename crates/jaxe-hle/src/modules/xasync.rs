         #![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use super::xgameruntime::{Guid, HRESULT, Interface, Methods, Object, S_OK, add_ref, missing};

 pub const PROVIDER: Guid = Guid {
    data1: 0x073b_7dcb,
    data2: 0x1fcf,
    data3: 0x4030,
    data4: [0x94, 0xbe, 0xe3, 0xc9, 0xeb, 0x62, 0x34, 0x28],
};

pub const E_PENDING: HRESULT = 0x8000_000A_u32 as i32;
pub const E_ABORT: HRESULT = 0x8000_4004_u32 as i32;
pub const E_NOTIMPL: HRESULT = 0x8000_4001_u32 as i32;
pub const E_INVALIDARG: HRESULT = 0x8007_0057_u32 as i32;
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007_007A_u32 as i32;
pub const E_ILLEGAL_METHOD_CALL: HRESULT = 0x8000_000E_u32 as i32;

const WORK: u32 = 0;
const COMPLETION: u32 = 1;
const INFINITE: u32 = u32::MAX;

type Callback = extern "system" fn(*mut c_void, bool);
type MonitorCallback = extern "system" fn(*mut c_void, *const Queue, u32);
type TerminatedCallback = extern "system" fn(*mut c_void);
type CompletionRoutine = extern "system" fn(*mut AsyncBlock);
type Provider = extern "system" fn(u32, *const ProviderData) -> HRESULT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Manual,
    ThreadPool,
    Serialized,
    Immediate,
}

impl Mode {
    fn from_raw(mode: u32) -> Option<Mode> {
        [
            Mode::Manual,
            Mode::ThreadPool,
            Mode::Serialized,
            Mode::Immediate,
        ]
        .get(mode as usize)
        .copied()
    }
}

 #[derive(Clone, Copy)]
struct Task {
    context: usize,
    callback: usize,
}

impl Task {
    fn new(context: *mut c_void, callback: Callback) -> Task {
        Task {
            context: context as usize,
            callback: callback as usize,
        }
    }

    fn run(self, canceled: bool) {
        let callback: Callback = unsafe { std::mem::transmute(self.callback) };
        callback(self.context as *mut c_void, canceled);
    }
}

struct Port {
    mode: Mode,
    tasks: Mutex<VecDeque<Task>>,
    ready: Condvar,
}

impl Port {
    fn new(mode: Mode) -> Arc<Port> {
        let port = Arc::new(Port {
            mode,
            tasks: Mutex::default(),
            ready: Condvar::new(),
        });
        if mode == Mode::Serialized {
            let worker = port.clone();
            std::thread::spawn(move || {
                jaxe_tracy::thread_name("xasync: serialized port");
                super::placement::title_thread();
                loop {
                    match worker.take(1000, || false) {
                        Some(task) => task.run(false),
                        None if Arc::strong_count(&worker) == 1 => break,
                        None => {}
                    }
                }
            });
        }
        port
    }

    fn submit(&self, task: Task, terminated: &AtomicBool) -> bool {
        match self.mode {
            Mode::Immediate => {
                if terminated.load(Ordering::Acquire) {
                    return false;
                }
                task.run(false);
                true
            }
            Mode::ThreadPool => {
                if terminated.load(Ordering::Acquire) {
                    return false;
                }
                POOL.submit(task);
                true
            }
            Mode::Manual | Mode::Serialized => {
                let mut tasks = lock(&self.tasks);
                if terminated.load(Ordering::Acquire) {
                    return false;
                }
                tasks.push_back(task);
                drop(tasks);
                self.ready.notify_one();
                true
            }
        }
    }

              fn take(&self, timeout_ms: u32, ended: impl Fn() -> bool) -> Option<Task> {
        let waiting = |t: &mut VecDeque<Task>| t.is_empty() && !ended();
        let tasks = lock(&self.tasks);
        let mut tasks = if timeout_ms == INFINITE {
            self.ready
                .wait_while(tasks, waiting)
                .unwrap_or_else(|e| e.into_inner())
        } else {
            let timeout = Duration::from_millis(timeout_ms.into());
            self.ready
                .wait_timeout_while(tasks, timeout, waiting)
                .unwrap_or_else(|e| e.into_inner())
                .0
        };
        tasks.pop_front()
    }
}

   struct Pool {
         state: Mutex<(VecDeque<Task>, usize)>,
    ready: Condvar,
}

static POOL: Pool = Pool {
    state: Mutex::new((VecDeque::new(), 0)),
    ready: Condvar::new(),
};

impl Pool {
    fn submit(&'static self, task: Task) {
        let mut state = lock(&self.state);
        state.0.push_back(task);
        if state.0.len() > state.1 {
            std::thread::spawn(move || {
                jaxe_tracy::thread_name("xasync: worker");
                super::placement::title_thread();
                self.work()
            });
        } else {
            self.ready.notify_one();
        }
    }

    fn work(&self) {
        let mut state = lock(&self.state);
        loop {
            while state.0.is_empty() {
                state.1 += 1;
                state = self.ready.wait(state).unwrap_or_else(|e| e.into_inner());
                state.1 -= 1;
            }
            let task = state.0.pop_front();
            drop(state);
            if let Some(task) = task {
                task.run(false);
            }
            state = lock(&self.state);
        }
    }
}

  pub struct Queue {
    ports: [Arc<Port>; 2],
    monitors: Mutex<Vec<(u64, usize, usize)>>,
    terminated: AtomicBool,
}

impl Queue {
    fn new(ports: [Arc<Port>; 2]) -> Arc<Queue> {
        Arc::new(Queue {
            ports,
            monitors: Mutex::default(),
            terminated: AtomicBool::new(false),
        })
    }

    fn submit(self: &Arc<Self>, port: u32, delay_ms: u32, task: Task) -> HRESULT {
        if port > COMPLETION {
            return E_INVALIDARG;
        }
        if self.terminated.load(Ordering::Acquire) {
            return E_ABORT;
        }
        if delay_ms == 0 {
            if !self.deliver(port, task) {
                return E_ABORT;
            }
        } else {
            let queue = self.clone();
            std::thread::spawn(move || {
                super::placement::title_thread();
                std::thread::sleep(Duration::from_millis(delay_ms.into()));
                if !queue.deliver(port, task) {
                    task.run(true);
                }
            });
        }
        S_OK
    }

         fn deliver(self: &Arc<Self>, port: u32, task: Task) -> bool {
        if !self.ports[port as usize].submit(task, &self.terminated) {
            return false;
        }
        let monitors = lock(&self.monitors).clone();
        for (_, context, callback) in monitors {
            let callback: MonitorCallback = unsafe { std::mem::transmute(callback) };
            callback(context as *mut c_void, Arc::as_ptr(self), port);
        }
        true
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

  static PROCESS_QUEUE: Mutex<Option<Option<Arc<Queue>>>> = Mutex::new(None);

fn process_queue() -> Option<Arc<Queue>> {
    lock(&PROCESS_QUEUE)
        .get_or_insert_with(|| {
            Some(Queue::new([
                Port::new(Mode::ThreadPool),
                Port::new(Mode::ThreadPool),
            ]))
        })
        .clone()
}

 fn queue(handle: *const Queue) -> Option<Arc<Queue>> {
    if handle.is_null() {
        return process_queue();
    }
    unsafe {
        Arc::increment_strong_count(handle);
        Some(Arc::from_raw(handle))
    }
}

pub fn XTaskQueueCreate(work: u32, completion: u32, out: *mut *const Queue) -> HRESULT {
    let (Some(work), Some(completion)) = (Mode::from_raw(work), Mode::from_raw(completion)) else {
        return E_INVALIDARG;
    };
    if out.is_null() {
        return E_INVALIDARG;
    }
    let queue = Queue::new([Port::new(work), Port::new(completion)]);
    unsafe { out.write(Arc::into_raw(queue)) };
    S_OK
}

 pub fn XTaskQueueGetPort(handle: *const Queue, port: u32, out: *mut *const c_void) -> HRESULT {
    let Some(queue) = queue(handle) else {
        return E_INVALIDARG;
    };
    if port > COMPLETION || out.is_null() {
        return E_INVALIDARG;
    }
    unsafe { out.write(Arc::as_ptr(&queue.ports[port as usize]).cast()) };
    S_OK
}

pub fn XTaskQueueCreateComposite(
    work: *const c_void,
    completion: *const c_void,
    out: *mut *const Queue,
) -> HRESULT {
    if work.is_null() || completion.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let port = |p: *const c_void| {
        unsafe {
            Arc::increment_strong_count(p.cast::<Port>());
            Arc::from_raw(p.cast::<Port>())
        }
    };
    let queue = Queue::new([port(work), port(completion)]);
    unsafe { out.write(Arc::into_raw(queue)) };
    S_OK
}

pub fn XTaskQueueDuplicateHandle(handle: *const Queue, out: *mut *const Queue) -> HRESULT {
    match queue(handle) {
        Some(queue) if !out.is_null() => {
            unsafe { out.write(Arc::into_raw(queue)) };
            S_OK
        }
        _ => E_INVALIDARG,
    }
}

pub fn XTaskQueueCloseHandle(handle: *const Queue) {
    if !handle.is_null() {
        unsafe { Arc::decrement_strong_count(handle) };
    }
}

   pub fn XTaskQueueDispatch(handle: *const Queue, port: u32, timeout_ms: u32) -> bool {
    let Some(queue) = queue(handle) else {
        return false;
    };
    let Some(port) = queue.ports.get(port as usize) else {
        return false;
    };
    if port.mode != Mode::Manual {
        return false;
    }
    match port.take(timeout_ms, || queue.terminated.load(Ordering::Acquire)) {
        Some(task) => {
            task.run(false);
            true
        }
        None => false,
    }
}

pub fn XTaskQueueSubmitDelayedCallback(
    handle: *const Queue,
    port: u32,
    delay_ms: u32,
    context: *mut c_void,
    callback: Option<Callback>,
) -> HRESULT {
    match (queue(handle), callback) {
        (Some(queue), Some(callback)) => queue.submit(port, delay_ms, Task::new(context, callback)),
        _ => E_INVALIDARG,
    }
}

  pub fn XTaskQueueTerminate(
    handle: *const Queue,
    _wait: bool,
    context: *mut c_void,
    callback: Option<TerminatedCallback>,
) -> HRESULT {
    let Some(queue) = queue(handle) else {
        return E_INVALIDARG;
    };
    queue.terminated.store(true, Ordering::Release);
    for port in &queue.ports {
        let pending: Vec<Task> = lock(&port.tasks).drain(..).collect();
        port.ready.notify_all();
        for task in pending {
            task.run(true);
        }
    }
    if let Some(callback) = callback {
        callback(context);
    }
    S_OK
}

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

pub fn XTaskQueueRegisterMonitor(
    handle: *const Queue,
    context: *mut c_void,
    callback: Option<MonitorCallback>,
    token: *mut u64,
) -> HRESULT {
    let (Some(queue), Some(callback)) = (queue(handle), callback) else {
        return E_INVALIDARG;
    };
    if token.is_null() {
        return E_INVALIDARG;
    }
    let id = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    lock(&queue.monitors).push((id, context as usize, callback as usize));
    unsafe { token.write(id) };
    S_OK
}

pub fn XTaskQueueUnregisterMonitor(handle: *const Queue, token: u64) {
    if let Some(queue) = queue(handle) {
        lock(&queue.monitors).retain(|m| m.0 != token);
    }
}

 pub fn XTaskQueueGetCurrentProcessTaskQueue(out: *mut *const Queue) -> bool {
    let found = process_queue();
    if !out.is_null() {
        unsafe { out.write(found.clone().map_or(std::ptr::null(), Arc::into_raw)) };
    }
    found.is_some()
}

pub fn XTaskQueueSetCurrentProcessTaskQueue(handle: *const Queue) {
    let new = if handle.is_null() {
        None
    } else {
        queue(handle)
    };
    *lock(&PROCESS_QUEUE) = Some(new);
}

 #[repr(C)]
pub struct AsyncBlock {
    pub queue: *const Queue,
    pub context: *mut c_void,
    pub callback: Option<CompletionRoutine>,
         pub internal: [usize; 4],
}

#[repr(C)]
pub struct ProviderData {
    pub block: *mut AsyncBlock,
    pub buffer_size: usize,
    pub buffer: *mut c_void,
    pub context: *mut c_void,
}

const OP_BEGIN: u32 = 0;
const OP_DO_WORK: u32 = 1;
const OP_GET_RESULT: u32 = 2;
const OP_CANCEL: u32 = 3;
const OP_CLEANUP: u32 = 4;

 struct Call {
    provider: Provider,
    context: usize,
    identity: usize,
    done: Mutex<bool>,
    finished: Condvar,
}

impl Call {
    fn provider(
        &self,
        op: u32,
        block: *mut AsyncBlock,
        size: usize,
        buffer: *mut c_void,
    ) -> HRESULT {
        let data = ProviderData {
            block,
            buffer_size: size,
            buffer,
            context: self.context as *mut c_void,
        };
        (self.provider)(op, &data)
    }
}

 static CALLS: LazyLock<Mutex<HashMap<usize, Arc<Call>>>> = LazyLock::new(Default::default);

fn call(block: *mut AsyncBlock) -> Option<Arc<Call>> {
    lock(&CALLS).get(&(block as usize)).cloned()
}

 fn words(block: *mut AsyncBlock) -> (&'static AtomicUsize, &'static AtomicUsize) {
    unsafe {
        let internal = std::ptr::addr_of_mut!((*block).internal).cast::<AtomicUsize>();
        (&*internal.add(1), &*internal.add(2))
    }
}

fn status(block: *mut AsyncBlock) -> HRESULT {
    words(block).0.load(Ordering::Acquire) as u32 as i32
}

fn release(block: *mut AsyncBlock) {
    let removed = lock(&CALLS).remove(&(block as usize));
    if let Some(call) = removed {
        call.provider(OP_CLEANUP, block, 0, std::ptr::null_mut());
    }
}

pub fn XAsyncBegin(
    block: *mut AsyncBlock,
    context: *mut c_void,
    identity: *const c_void,
    _identity_name: *const u8,
    provider: Option<Provider>,
) -> HRESULT {
    let Some(provider) = provider else {
        return E_INVALIDARG;
    };
    if block.is_null() {
        return E_INVALIDARG;
    }
    let call = Arc::new(Call {
        provider,
        context: context as usize,
        identity: identity as usize,
        done: Mutex::new(false),
        finished: Condvar::new(),
    });
    {
        let mut calls = lock(&CALLS);
        if calls.contains_key(&(block as usize)) {
            return E_INVALIDARG;
        }
        let (status, size) = words(block);
        status.store(E_PENDING as u32 as usize, Ordering::Release);
        size.store(0, Ordering::Release);
        calls.insert(block as usize, call.clone());
    }
    let hr = call.provider(OP_BEGIN, block, 0, std::ptr::null_mut());
    if hr < 0 {
        XAsyncComplete(block, hr, 0);
    }
    S_OK
}

 pub fn XAsyncSchedule(block: *mut AsyncBlock, delay_ms: u32) -> HRESULT {
    extern "system" fn work(block: *mut c_void, canceled: bool) {
        let block = block.cast::<AsyncBlock>();
        let Some(call) = call(block) else { return };
        let hr = if canceled {
            E_ABORT
        } else {
            call.provider(OP_DO_WORK, block, 0, std::ptr::null_mut())
        };
        if hr != E_PENDING {
            XAsyncComplete(block, hr, 0);
        }
    }
    if block.is_null() || call(block).is_none() {
        return E_INVALIDARG;
    }
    let handle = unsafe { (*block).queue };
    match queue(handle) {
        Some(queue) => queue.submit(WORK, delay_ms, Task::new(block.cast(), work)),
        None => E_INVALIDARG,
    }
}

  pub fn XAsyncComplete(block: *mut AsyncBlock, result: HRESULT, required_size: usize) {
    let Some(call) = call(block) else { return };
    complete_call(call, block, result, required_size);
}

   fn complete_with_context(
    block: *mut AsyncBlock,
    expected_context: usize,
    result: HRESULT,
    required_size: usize,
) {
    let Some(call) = call(block) else { return };
    if call.context != expected_context {
        return;
    }
    complete_call(call, block, result, required_size);
}

fn complete_call(call: Arc<Call>, block: *mut AsyncBlock, result: HRESULT, required_size: usize) {
    extern "system" fn complete(block: *mut c_void, _canceled: bool) {
        let block = block.cast::<AsyncBlock>();
        if let Some(routine) = unsafe { (*block).callback } {
            routine(block);
        }
    }
    if result == E_PENDING {
        return;
    }
    let mut done = lock(&call.done);
    if *done {
        return;
    }
    let (handle, routine) = unsafe { ((*block).queue, (*block).callback) };
    let (status, size) = words(block);
    if result < 0 || required_size == 0 {
        release(block);
    }
    size.store(required_size, Ordering::Release);
    status.store(result as u32 as usize, Ordering::Release);
    *done = true;
    call.finished.notify_all();
    drop(done);
    if routine.is_some() {
        let task = Task::new(block.cast(), complete);
        match queue(handle) {
            Some(queue) if queue.submit(COMPLETION, 0, task) == S_OK => {}
            _ => task.run(true),
        }
    }
}

pub fn XAsyncGetStatus(block: *mut AsyncBlock, wait: bool) -> HRESULT {
    if block.is_null() {
        return E_INVALIDARG;
    }
    if wait && let Some(call) = call(block) {
        let done = lock(&call.done);
        drop(call.finished.wait_while(done, |d| !*d));
    }
    status(block)
}

pub fn XAsyncGetResultSize(block: *mut AsyncBlock, out: *mut usize) -> HRESULT {
    if block.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let hr = status(block);
    if hr >= 0 {
        unsafe { out.write(words(block).1.load(Ordering::Acquire)) };
    }
    hr
}

  pub fn XAsyncCancel(block: *mut AsyncBlock) {
    if let Some(call) = call(block) {
        call.provider(OP_CANCEL, block, 0, std::ptr::null_mut());
        XAsyncComplete(block, E_ABORT, 0);
    }
}

 pub fn XAsyncGetResult(
    block: *mut AsyncBlock,
    identity: *const c_void,
    buffer_size: usize,
    buffer: *mut c_void,
    used: *mut usize,
) -> HRESULT {
    if block.is_null() {
        return E_INVALIDARG;
    }
    let hr = status(block);
    let size = words(block).1.load(Ordering::Acquire);
    if hr < 0 || size == 0 {
        if hr >= 0 && !used.is_null() {
            unsafe { used.write(0) };
        }
        return hr;
    }
    let call = {
        let mut calls = lock(&CALLS);
        let Some(call) = calls.get(&(block as usize)) else {
            return E_ILLEGAL_METHOD_CALL;
        };
        if call.identity != identity as usize {
            return E_INVALIDARG;
        }
        if buffer_size < size || buffer.is_null() {
            return E_NOT_SUFFICIENT_BUFFER;
        }
        calls.remove(&(block as usize)).expect("checked present")
    };
    let hr = call.provider(OP_GET_RESULT, block, buffer_size, buffer);
    if !used.is_null() {
        unsafe { used.write(size) };
    }
    call.provider(OP_CLEANUP, block, 0, std::ptr::null_mut());
    hr
}

  pub fn finished(block: *mut AsyncBlock, identity: *const c_void, hr: HRESULT) -> HRESULT {
    finished_with(
        block,
        identity,
        if hr < 0 { Err(hr) } else { Ok(Vec::new()) },
    )
}

  pub fn finished_with(
    block: *mut AsyncBlock,
    identity: *const c_void,
    result: Result<Vec<u8>, HRESULT>,
) -> HRESULT {
    type Data = Result<Vec<u8>, HRESULT>;
    extern "system" fn provider(op: u32, data: *const ProviderData) -> HRESULT {
        let data = unsafe { &*data };
        let result = data.context.cast::<Data>();
        match op {
            OP_CLEANUP => drop(unsafe { Box::from_raw(result) }),
            OP_BEGIN => {
                let (hr, len) = match unsafe { &*result } {
                    Ok(bytes) => (S_OK, bytes.len()),
                    Err(hr) => (*hr, 0),
                };
                XAsyncComplete(data.block, hr, len);
            }
            OP_GET_RESULT => unsafe {
                if let Ok(bytes) = &*result {
                    data.buffer
                        .cast::<u8>()
                        .copy_from(bytes.as_ptr(), bytes.len());
                }
            },
            _ => {}
        }
        S_OK
    }
    let context = Box::into_raw(Box::new(result));
    let hr = XAsyncBegin(
        block,
        context.cast(),
        identity,
        std::ptr::null(),
        Some(provider),
    );
    if hr < 0 {
        drop(unsafe { Box::from_raw(context) });
    }
    hr
}

  pub fn pending_with(
    block: *mut AsyncBlock,
    identity: *const c_void,
    work: impl FnOnce() -> Result<Vec<u8>, HRESULT> + Send + 'static,
) -> HRESULT {
    type WorkFn = Box<dyn FnOnce() -> Result<Vec<u8>, HRESULT> + Send>;
    struct PendingData {
        inner: Mutex<(Option<WorkFn>, Vec<u8>)>,
        cleaned: AtomicBool,
    }
    extern "system" fn provider(op: u32, data: *const ProviderData) -> HRESULT {
        let data = unsafe { &*data };
        let state = data.context.cast::<PendingData>();
        match op {
            OP_CLEANUP => {
                let arc = unsafe { Arc::from_raw(state) };
                arc.cleaned.store(true, Ordering::Release);
            }
            OP_BEGIN => {
                let worker_state = unsafe {
                    Arc::increment_strong_count(state);
                    Arc::from_raw(state)
                };
                let work = worker_state.inner.lock().unwrap_or_else(|e| e.into_inner()).0.take();
                let (block, context) = (data.block as usize, Arc::as_ptr(&worker_state) as usize);
                std::thread::spawn(move || {
                    jaxe_tracy::thread_name("xasync: asynchronous work");
                    super::placement::title_thread();
                    let result = work.map_or(Err(E_ABORT), |work| work());
                    if worker_state.cleaned.load(Ordering::Acquire) {
                        return;
                    }
                    let (hr, len) = match &result {
                        Ok(bytes) => (S_OK, bytes.len()),
                        Err(hr) => (*hr, 0),
                    };
                    if let Ok(bytes) = result {
                        worker_state.inner.lock().unwrap_or_else(|e| e.into_inner()).1 = bytes;
                    }
                    complete_with_context(block as *mut AsyncBlock, context, hr, len);
                });
            }
            OP_GET_RESULT => unsafe {
                let inner = (*state).inner.lock().unwrap_or_else(|e| e.into_inner());
                data.buffer
                    .cast::<u8>()
                    .copy_from(inner.1.as_ptr(), inner.1.len());
            },
            _ => {}
        }
        S_OK
    }
    let state = Arc::new(PendingData {
        inner: Mutex::new((Some(Box::new(work)), Vec::new())),
        cleaned: AtomicBool::new(false),
    });
    let context = Arc::into_raw(state);
    let hr = XAsyncBegin(block, context.cast_mut().cast(), identity, std::ptr::null(), Some(provider));
    if hr < 0 {
        drop(unsafe { Arc::from_raw(context) });
    }
    hr
}

  pub fn result<T>(block: *mut AsyncBlock, identity: *const c_void, out: *mut T) -> HRESULT {
    XAsyncGetResult(
        block,
        identity,
        size_of::<T>(),
        out.cast(),
        std::ptr::null_mut(),
    )
}

 pub fn bytes<T: Copy>(value: T) -> Vec<u8> {
    unsafe { std::slice::from_raw_parts((&raw const value).cast::<u8>(), size_of::<T>()) }.to_vec()
}

type Work = extern "system" fn(*mut AsyncBlock) -> HRESULT;

  pub fn XAsyncRun(block: *mut AsyncBlock, work: Option<Work>) -> HRESULT {
    extern "system" fn provider(op: u32, data: *const ProviderData) -> HRESULT {
        let data = unsafe { &*data };
        match op {
            OP_BEGIN => XAsyncSchedule(data.block, 0),
            OP_DO_WORK => {
                let work = unsafe { std::mem::transmute::<*mut c_void, Work>(data.context) };
                work(data.block)
            }
            _ => S_OK,
        }
    }
    let Some(work) = work else {
        return E_INVALIDARG;
    };
    let identity = XAsyncRun as *const c_void;
    XAsyncBegin(
        block,
        work as *mut c_void,
        identity,
        std::ptr::null(),
        Some(provider),
    )
}


pub static OBJECT: Object = Object::new("task queue", &VTABLE);

 pub const INTERFACES: &[Interface] = &[(PROVIDER, PROVIDER, &OBJECT)];

type This = *const Object;
extern "system" fn m_get_status(_: This, b: *mut AsyncBlock, wait: u8) -> HRESULT {
    XAsyncGetStatus(b, wait != 0)
}
extern "system" fn m_get_result_size(_: This, b: *mut AsyncBlock, out: *mut usize) -> HRESULT {
    XAsyncGetResultSize(b, out)
}
extern "system" fn m_cancel(_: This, b: *mut AsyncBlock) {
    XAsyncCancel(b)
}
extern "system" fn m_run(_: This, b: *mut AsyncBlock, work: Option<Work>) -> HRESULT {
    XAsyncRun(b, work)
}
extern "system" fn m_begin(
    _: This,
    b: *mut AsyncBlock,
    context: *mut c_void,
    identity: *const c_void,
    name: *const u8,
    provider: Option<Provider>,
) -> HRESULT {
    XAsyncBegin(b, context, identity, name, provider)
}
extern "system" fn m_schedule(_: This, b: *mut AsyncBlock, delay: u32) -> HRESULT {
    XAsyncSchedule(b, delay)
}
extern "system" fn m_complete(_: This, b: *mut AsyncBlock, hr: HRESULT, size: usize) {
    XAsyncComplete(b, hr, size)
}
extern "system" fn m_get_result(
    _: This,
    b: *mut AsyncBlock,
    identity: *const c_void,
    size: usize,
    buffer: *mut c_void,
    used: *mut usize,
) -> HRESULT {
    XAsyncGetResult(b, identity, size, buffer, used)
}
extern "system" fn m_create(
    _: This,
    work: u32,
    completion: u32,
    out: *mut *const Queue,
) -> HRESULT {
    XTaskQueueCreate(work, completion, out)
}
extern "system" fn m_create_composite(
    _: This,
    work: *const c_void,
    completion: *const c_void,
    out: *mut *const Queue,
) -> HRESULT {
    XTaskQueueCreateComposite(work, completion, out)
}
extern "system" fn m_get_port(
    _: This,
    q: *const Queue,
    port: u32,
    out: *mut *const c_void,
) -> HRESULT {
    XTaskQueueGetPort(q, port, out)
}
extern "system" fn m_duplicate(_: This, q: *const Queue, out: *mut *const Queue) -> HRESULT {
    XTaskQueueDuplicateHandle(q, out)
}
extern "system" fn m_dispatch(_: This, q: *const Queue, port: u32, timeout: u32) -> bool {
    XTaskQueueDispatch(q, port, timeout)
}
extern "system" fn m_close(_: This, q: *const Queue) {
    XTaskQueueCloseHandle(q)
}
extern "system" fn m_submit(
    _: This,
    q: *const Queue,
    port: u32,
    context: *mut c_void,
    callback: Option<Callback>,
) -> HRESULT {
    XTaskQueueSubmitDelayedCallback(q, port, 0, context, callback)
}
extern "system" fn m_submit_delayed(
    _: This,
    q: *const Queue,
    port: u32,
    delay: u32,
    context: *mut c_void,
    callback: Option<Callback>,
) -> HRESULT {
    XTaskQueueSubmitDelayedCallback(q, port, delay, context, callback)
}
extern "system" fn m_terminate(
    _: This,
    q: *const Queue,
    wait: u8,
    context: *mut c_void,
    callback: Option<TerminatedCallback>,
) -> HRESULT {
    XTaskQueueTerminate(q, wait != 0, context, callback)
}
extern "system" fn m_register_monitor(
    _: This,
    q: *const Queue,
    context: *mut c_void,
    callback: Option<MonitorCallback>,
    token: *mut u64,
) -> HRESULT {
    XTaskQueueRegisterMonitor(q, context, callback, token)
}
extern "system" fn m_unregister_monitor(_: This, q: *const Queue, token: u64) {
    XTaskQueueUnregisterMonitor(q, token)
}
extern "system" fn m_get_process_queue(_: This, out: *mut *const Queue) -> bool {
    XTaskQueueGetCurrentProcessTaskQueue(out)
}
extern "system" fn m_set_process_queue(_: This, q: *const Queue) {
    XTaskQueueSetCurrentProcessTaskQueue(q)
}
  extern "system" fn m_check_thread(_: This) {}

static VTABLE: Methods<31> = Methods([
    missing::<0> as *const (),          
    add_ref as *const (),               
    add_ref as *const (),               
    m_get_status as *const (),          
    m_get_result_size as *const (),     
    m_cancel as *const (),              
    m_run as *const (),                 
    m_begin as *const (),               
    missing::<8> as *const (),          
    m_schedule as *const (),            
    m_complete as *const (),            
    m_get_result as *const (),          
    m_create as *const (),              
    m_create_composite as *const (),    
    m_get_port as *const (),            
    m_duplicate as *const (),           
    m_dispatch as *const (),            
    m_close as *const (),               
    m_submit as *const (),              
    m_submit_delayed as *const (),      
    missing::<20> as *const (),         
    missing::<21> as *const (),         
    m_terminate as *const (),           
    m_register_monitor as *const (),    
    m_unregister_monitor as *const (),  
    m_get_process_queue as *const (),   
    m_set_process_queue as *const (),   
    missing::<27> as *const (),         
    missing::<28> as *const (),         
    m_check_thread as *const (),        
    missing::<30> as *const (),         
]);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    fn manual_queue() -> *const Queue {
        let mut q = std::ptr::null();
        assert_eq!(XTaskQueueCreate(0, 0, &mut q), S_OK);
        assert!(!q.is_null());
        q
    }

    #[test]
    fn pending_with_cancel_before_worker_finishes_does_not_uaf_or_corrupt_reused_block() {
        let q = manual_queue();
        let mut block = Box::new(AsyncBlock {
            queue: q,
            context: std::ptr::null_mut(),
            callback: None,
            internal: [0; 4],
        });
        let identity = 0x1111usize as *const c_void;
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();

        assert_eq!(
            pending_with(&mut *block, identity, move || {
                let _ = rx.recv();
                let _ = done_tx.send(());
                Ok(vec![1, 2, 3, 4])
            }),
            S_OK
        );
        assert_eq!(XAsyncGetStatus(&mut *block, false), E_PENDING);

        XAsyncCancel(&mut *block);
        assert_eq!(XAsyncGetStatus(&mut *block, false), E_ABORT);

        let (tx2, rx2) = std::sync::mpsc::channel::<()>();
        let identity2 = 0x2222usize as *const c_void;
        assert_eq!(
            pending_with(&mut *block, identity2, move || {
                let _ = rx2.recv();
                Ok(vec![9, 8])
            }),
            S_OK
        );

        tx.send(()).unwrap();
        done_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(XAsyncGetStatus(&mut *block, false), E_PENDING);

        tx2.send(()).unwrap();
        assert_eq!(XAsyncGetStatus(&mut *block, true), S_OK);
        let mut out = [0u8; 2];
        let mut used = 0usize;
        assert_eq!(XAsyncGetResult(&mut *block, identity2, out.len(), out.as_mut_ptr().cast(), &mut used), S_OK);
        assert_eq!(used, 2);
        assert_eq!(out, [9, 8]);
        XTaskQueueCloseHandle(q);
    }

    #[test]
    fn get_result_claims_call_exclusively_under_concurrent_callers() {
        let q = manual_queue();
        let identity = 0x3333usize as *const c_void;
        for _ in 0..32 {
            let mut block = Box::new(AsyncBlock {
                queue: q,
                context: std::ptr::null_mut(),
                callback: None,
                internal: [0; 4],
            });
            assert_eq!(finished_with(&mut *block, identity, Ok(vec![0xDE, 0xAD, 0xBE, 0xEF])), S_OK);
            assert_eq!(XAsyncGetStatus(&mut *block, true), S_OK);

            let mut tiny = [0u8; 2];
            assert_eq!(
                XAsyncGetResult(&mut *block, identity, tiny.len(), tiny.as_mut_ptr().cast(), std::ptr::null_mut()),
                E_NOT_SUFFICIENT_BUFFER
            );

            let block_addr = (&mut *block as *mut AsyncBlock) as usize;
            let id_addr = identity as usize;
            let barrier = Arc::new(Barrier::new(2));
            let b1 = barrier.clone();
            let t1 = std::thread::spawn(move || {
                let mut buf = [0u8; 4];
                b1.wait();
                let hr = XAsyncGetResult(
                    block_addr as *mut AsyncBlock,
                    id_addr as *const c_void,
                    buf.len(),
                    buf.as_mut_ptr().cast(),
                    std::ptr::null_mut(),
                );
                (hr, buf)
            });
            let mut buf2 = [0u8; 4];
            barrier.wait();
            let hr2 = XAsyncGetResult(&mut *block, identity, buf2.len(), buf2.as_mut_ptr().cast(), std::ptr::null_mut());
            let (hr1, buf1) = t1.join().unwrap();

            assert!(
                (hr1 == S_OK && buf1 == [0xDE, 0xAD, 0xBE, 0xEF] && hr2 == E_ILLEGAL_METHOD_CALL)
                    || (hr2 == S_OK && buf2 == [0xDE, 0xAD, 0xBE, 0xEF] && hr1 == E_ILLEGAL_METHOD_CALL),
                "unexpected results: hr1={hr1:#x} hr2={hr2:#x}"
            );
        }
        XTaskQueueCloseHandle(q);
    }

    #[test]
    fn delayed_callback_on_terminated_queue_runs_canceled_and_is_not_enqueued() {
        extern "system" fn cb(ctx: *mut c_void, canceled: bool) {
            let flag = unsafe { &*ctx.cast::<AtomicUsize>() };
            flag.store(if canceled { 2 } else { 1 }, Ordering::Release);
        }

        let q = manual_queue();
        let state = Box::new(AtomicUsize::new(0));
        assert_eq!(
            XTaskQueueSubmitDelayedCallback(q, WORK, 25, (&*state as *const AtomicUsize).cast_mut().cast(), Some(cb)),
            S_OK
        );
        assert_eq!(XTaskQueueTerminate(q, true, std::ptr::null_mut(), None), S_OK);

        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        while state.load(Ordering::Acquire) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(state.load(Ordering::Acquire), 2, "delayed callback must run with canceled=true");
        assert!(!XTaskQueueDispatch(q, WORK, 0), "terminated queue must not enqueue delayed task");
        XTaskQueueCloseHandle(q);
    }
}
