extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fill_row_0(mut row: Ptr<i8>, mut c: i8) {
    elem!(row, 0).write(c);
    elem!(row, 1).write((('\0' as i32) as i8));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let grid: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(
        (0..3)
            .map(|_| (0..6).map(|_| 0_i8).collect::<Box<[i8]>>())
            .collect::<Box<[Box<[i8]>]>>(),
    ));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                ({
                    fill_row_0({ grid.decay().offset((*i.borrow())).decay() }, {
                        ((('a' as i32) + (*i.borrow())) as i8)
                    })
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ (((*grid.borrow())[(0) as usize][(0) as usize] as i32) == ('a' as i32)) }));
    assert!(({ (((*grid.borrow())[(1) as usize][(0) as usize] as i32) == ('b' as i32)) }));
    assert!(({ (((*grid.borrow())[(2) as usize][(0) as usize] as i32) == ('c' as i32)) }));
    assert!(({ (((*grid.borrow())[(1) as usize][(1) as usize] as i32) == ('\0' as i32)) }));
    (*grid.borrow_mut())[(2) as usize][(5) as usize] = (('z' as i32) as i8);
    assert!(({ (((*grid.borrow())[(2) as usize][(5) as usize] as i32) == ('z' as i32)) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
