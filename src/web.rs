//! What the web page calls. It writes a file to `room(len)`, calls `make`, and reads `out(0..4)`: the findings as JSON, the
//! page as Outlook shows it, the email as it is, and the email made safe to show. After `fix`, 0 says what was corrected and 1 is the corrected email. `make(1)` lets both load pictures from the web.

use crate::{json::quote, mail, remote, show_with};
use std::cell::RefCell;

thread_local! {
    static IN: RefCell<Vec<u8>> = const { RefCell::new(vec![]) };
    static OUT: RefCell<[String; 4]> = const { RefCell::new([String::new(), String::new(), String::new(), String::new()]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    IN.with_borrow_mut(|v| {
        *v = vec![0; len];
        v.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn make(images: u32) {
    OUT.set(match mail::html(&IN.take()) {
        Ok(h) => {
            let s = show_with(&h, images != 0);
            let safe = remote::guard(&h, images != 0);
            [s.json(""), s.html, h, safe]
        }
        Err(e) => [format!("{{\"error\":{}}}", quote(&e)), String::new(), String::new(), String::new()],
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn fix() {
    OUT.set(match mail::html(&IN.take()) {
        Ok(h) => {
            let f = crate::fix::fix(&h);
            [f.json(""), f.html, String::new(), String::new()]
        }
        Err(e) => [
            format!("{{\"error\":{}}}", quote(&e)),
            String::new(),
            String::new(),
            String::new(),
        ],
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn out(i: usize) -> *const u8 {
    OUT.with_borrow(|o| o[i % 4].as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn len(i: usize) -> usize {
    OUT.with_borrow(|o| o[i % 4].len())
}
