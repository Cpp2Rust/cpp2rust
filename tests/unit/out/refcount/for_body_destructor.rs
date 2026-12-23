extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Guard {
    #[offset(0)]
    pub digit: i32,
}
impl Guard {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.digit) != 0);
    }
}
impl Destructible for Guard {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"%d ", this.with(|__s| __s.digit));
    }
}
pub fn step_0(i: LvalueRef<i32>) {
    let i = i.as_pointer();
    printf!(b"9 ");
    i.with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"normal/continue: ");
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 2) {
            'for_body: {
                let first: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 1 }));
                let _dtor_first = DestroyGuard::new(&first);
                let second: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 2 }));
                let _dtor_second = DestroyGuard::new(&second);
                if ((*i.borrow()) == 0) {
                    break 'for_body;
                }
            }
            ({ step_0(LvalueRef::bind(i.as_pointer())) });
        }
    }
    printf!(b"\nbreak: ");
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 2) {
            'for_body: {
                let g: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 3 }));
                let _dtor_g = DestroyGuard::new(&g);
                break 'loop_;
            }
            ({ step_0(LvalueRef::bind(i.as_pointer())) });
        }
    }
    printf!(b"\nnested for: ");
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 1) {
            'for_body: {
                let outer: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 4 }));
                let _dtor_outer = DestroyGuard::new(&outer);
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*j.borrow()) < 2) {
                        'for_body: {
                            let inner: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 5 }));
                            let _dtor_inner = DestroyGuard::new(&inner);
                            if ((*j.borrow()) == 0) {
                                break 'for_body;
                            }
                            break 'loop_;
                        }
                        ({ step_0(LvalueRef::bind(j.as_pointer())) });
                    }
                }
                break 'for_body;
            }
            ({ step_0(LvalueRef::bind(i.as_pointer())) });
        }
    }
    printf!(b"\ninner while/do/range: ");
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 1) {
            'for_body: {
                let outer: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 4 }));
                let _dtor_outer = DestroyGuard::new(&outer);
                let mut j: i32 = 0;
                'loop_: while ((*j.prefix_inc()) < 3) {
                    let inner: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 5 }));
                    let _dtor_inner = DestroyGuard::new(&inner);
                    if (j == 1) {
                        continue 'loop_;
                    }
                    break;
                }
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    let inner: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 6 }));
                    let _dtor_inner = DestroyGuard::new(&inner);
                    continue 'loop_;
                }
                let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(values.decay().offset((2_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut value: i32 = ((*__begin2.borrow()).read());
                        let inner: Value<Guard> = Rc::new(RefCell::new(Guard { digit: value }));
                        let _dtor_inner = DestroyGuard::new(&inner);
                        if (value == 1) {
                            continue 'loop_;
                        }
                        break;
                    }
                }
                break 'for_body;
            }
            ({ step_0(LvalueRef::bind(i.as_pointer())) });
        }
    }
    printf!(b"\ncondition: ");
    {
        let mut i: i32 = 2;
        'loop_: loop {
            let condition: Value<Guard> = Rc::new(RefCell::new(Guard { digit: i }));
            let _dtor_condition = DestroyGuard::new(&condition);
            if !({ Guard::to_bool(LvalueRef::bind(condition.as_pointer())) }) {
                break;
            }
            'for_body: {
                let body: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 4 }));
                let _dtor_body = DestroyGuard::new(&body);
                if (i == 2) {
                    break 'for_body;
                }
            }
            {
                i.prefix_dec();
                printf!(b"inc%d ", { (*condition.borrow()).digit })
            };
        }
    }
    printf!(b"\ninit/noncompound: ");
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        let init: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 5 }));
        let _dtor_init = DestroyGuard::new(&init);
        'loop_: while ((*i.borrow()) < 2) {
            'for_body: {
                let body: Value<Guard> = Rc::new(RefCell::new(Guard { digit: 6 }));
                let _dtor_body = DestroyGuard::new(&body);
            }
            ({ step_0(LvalueRef::bind(i.as_pointer())) });
        }
    }
    printf!(b"\nno increment: ");
    {
        let mut j: i32 = 0;
        'loop_: while (j < 2) {
            let g: Value<Guard> = Rc::new(RefCell::new(Guard {
                digit: (*j.prefix_inc()),
            }));
            let _dtor_g = DestroyGuard::new(&g);
            continue 'loop_;
        }
    }
    printf!(b"\n");
    return 0;
}
pub fn __cpp2rust_init_globals() {}
