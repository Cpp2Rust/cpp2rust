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
    let a: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_1 = Rc::new(RefCell::new(1))),) {
            (__tmp_0,) => {
                ({
                    (*a.borrow_mut())
                        .subscript_move((__tmp_0), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(10)
    };
    object!(b, (Map<i32, (Value<i32>, Value<i32>)>), |b| {
        CopyConstructible::copy_constructor((b.clone()), (a.as_pointer()).bind_lvalue_const())
    });
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_3 = Rc::new(RefCell::new(1))),) {
            (__tmp_2,) => {
                ({
                    (*b.borrow_mut())
                        .subscript_move((__tmp_2), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(20)
    };
    assert!(
        (((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_4,) => {
                ({
                    (*a.borrow_mut())
                        .subscript_move((__tmp_4), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .read())
            == 10)
    );
    let x: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_x = std::mem::DropGuard::new(x.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_6 = Rc::new(RefCell::new(2))),) {
            (__tmp_5,) => {
                ({
                    (*x.borrow_mut())
                        .subscript_move((__tmp_5), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(3)
    };
    object!(y, (Map<i32, (Value<i32>, Value<i32>)>), |y| {
        CopyConstructible::copy_constructor((y.clone()), (x.as_pointer()).bind_lvalue_const())
    });
    {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_8 = Rc::new(RefCell::new(2))),) {
            (__tmp_7,) => {
                ({
                    (*y.borrow_mut())
                        .subscript_move((__tmp_7), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(4)
    };
    assert!(
        (((match ((Rc::new(RefCell::new(2))).as_pointer(),) {
            (__tmp_9,) => {
                ({
                    (*x.borrow_mut())
                        .subscript_move((__tmp_9), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .read())
            == 3)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
