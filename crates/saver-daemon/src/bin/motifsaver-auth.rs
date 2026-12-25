//! `motifsaver-auth`: checks your own login password through PAM.
//!
//! Reads one line from standard input; exits 0 if it is right. PAM reads the
//! hash with its own set-group-id helper, so this needs no special rights.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::io::BufRead;

#[repr(C)]
struct Message {
    style: c_int,
    text: *const c_char,
}

#[repr(C)]
struct Response {
    text: *mut c_char,
    code: c_int,
}

#[repr(C)]
struct Conversation {
    answer: extern "C" fn(c_int, *mut *const Message, *mut *mut Response, *mut c_void) -> c_int,
    data: *mut c_void,
}

/// The start of `struct passwd`; only the name is read.
#[repr(C)]
struct Passwd {
    name: *const c_char,
}

#[link(name = "pam")]
extern "C" {
    fn pam_start(service: *const c_char, user: *const c_char, talk: *const Conversation, handle: *mut *mut c_void) -> c_int;
    fn pam_authenticate(handle: *mut c_void, flags: c_int) -> c_int;
    fn pam_end(handle: *mut c_void, status: c_int) -> c_int;
}

extern "C" {
    fn getuid() -> u32;
    fn getpwuid(uid: u32) -> *const Passwd;
    fn calloc(count: usize, size: usize) -> *mut c_void;
    fn strdup(text: *const c_char) -> *mut c_char;
}

/// PAM's request for an answer that is not echoed: the password.
const PROMPT_ECHO_OFF: c_int = 1;
const SUCCESS: c_int = 0;
const BUFFER_ERROR: c_int = 5;

/// Gives PAM the password for each hidden prompt. PAM frees what is returned.
extern "C" fn answer(
    count: c_int,
    messages: *mut *const Message,
    responses: *mut *mut Response,
    data: *mut c_void,
) -> c_int {
    // SAFETY: PAM passes `count` messages and takes ownership of the array and
    // strings, which therefore come from the C allocator. `data` is the
    // password, which outlives the PAM handle.
    unsafe {
        let count = count.max(0) as usize;
        let array = calloc(count, size_of::<Response>()).cast::<Response>();
        if array.is_null() {
            return BUFFER_ERROR;
        }
        for i in 0..count {
            if (**messages.add(i)).style == PROMPT_ECHO_OFF {
                (*array.add(i)).text = strdup(data.cast::<c_char>());
            }
        }
        *responses = array;
    }
    SUCCESS
}

fn check(password: &CStr) -> bool {
    let service = if std::path::Path::new("/etc/pam.d/motifsaver").exists() { c"motifsaver" } else { c"login" };
    let talk = Conversation { answer, data: password.as_ptr().cast_mut().cast() };
    // SAFETY: every pointer is valid for the whole exchange, and the handle is
    // only used after `pam_start` succeeds.
    unsafe {
        let user = getpwuid(getuid());
        if user.is_null() {
            return false;
        }
        let mut handle = std::ptr::null_mut();
        if pam_start(service.as_ptr(), (*user).name, &talk, &mut handle) != SUCCESS {
            return false;
        }
        let status = pam_authenticate(handle, 0);
        pam_end(handle, status);
        status == SUCCESS
    }
}

fn main() {
    if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        // Echo off, so that a test by hand does not show the password.
        let _ = std::process::Command::new("stty").arg("-echo").status();
        eprint!("Password: ");
    }
    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    let terminal = std::io::IsTerminal::is_terminal(&std::io::stdin());
    if terminal {
        let _ = std::process::Command::new("stty").arg("echo").status();
        eprintln!();
    }
    let password = CString::new(line.strip_suffix('\n').unwrap_or(&line));
    let right = read.is_ok() && password.is_ok_and(|p| check(&p));
    if terminal {
        eprintln!("{}", if right { "correct" } else { "wrong" });
    }
    std::process::exit(if right { 0 } else { 1 });
}
