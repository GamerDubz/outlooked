//! What the web page calls. It writes a file to `room(len)`, calls `make`, and reads `out(0..3)`: the findings as JSON, the
//! page as Outlook shows it, and the email as it is.

use crate::{json::quote, mail, show};
use std::cell::RefCell;

thread_local! {
    static IN: RefCell<Vec<u8>> = const { RefCell::new(vec![]) };
    static OUT: RefCell<[String; 3]> = const { RefCell::new([String::new(), String::new(), String::new()]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    IN.with_borrow_mut(|v| {
        *v = vec![0; len];
        v.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn make() {
    OUT.set(match mail::html(&IN.take()) {
        Ok(h) => {
            let s = show(&h);
            [s.json(""), s.html, h]
        }
        Err(e) => [format!("{{\"error\":{}}}", quote(&e)), String::new(), String::new()],
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn out(i: usize) -> *const u8 {
    OUT.with_borrow(|o| o[i % 3].as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn len(i: usize) -> usize {
    OUT.with_borrow(|o| o[i % 3].len())
}
