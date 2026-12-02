extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_0.as_pointer())
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_1.as_pointer())
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(9));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_2.as_pointer())
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_3.as_pointer())
    });
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(8));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_4.as_pointer())
    });
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_5.as_pointer())
    });
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(7));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_6.as_pointer())
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(4));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_7.as_pointer())
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_8.as_pointer())
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(6));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_9.as_pointer())
    });
    {
        let mut __tmp_10 = { v.decay().begin() };
        let __n = v.decay().end().iter_distance(&__tmp_10);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_10.iter_at(__x), &__tmp_10.iter_at(__y)));
        reorder(__order, |__i| __tmp_10.iter_at(__i));
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*v.borrow()).len()).wrapping_sub(1_usize)) {
            'for_body: {
                assert!(
                    ({ (*v.borrow())[(i as usize)] } < {
                        (*v.borrow())[(((i).wrapping_add(1_u32)) as usize)]
                    })
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
