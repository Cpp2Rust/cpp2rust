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
    let v: Value<Vec<Vec<Vec<Vec<i8>>>>> = Rc::new(RefCell::new(Vec::new()));
    {
        (*v.borrow_mut()).push(Vec::new());
    };
    {
        (*v.borrow_mut()).push(Vec::new());
    };
    let row: Value<Vec<Vec<i8>>> = Rc::new(RefCell::new(Vec::new()));
    match (Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"a").to_c_bytes();
        __bytes.push(0);
        __bytes
    }))
    .as_pointer(),)
    {
        (__tmp_0,) => {
            let __a1 = __tmp_0.with_mut(|__v| std::mem::replace(__v, vec![0]));
            (*row.borrow_mut()).push(__a1)
        }
    };
    match (Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"bc").to_c_bytes();
        __bytes.push(0);
        __bytes
    }))
    .as_pointer(),)
    {
        (__tmp_1,) => {
            let __a1 = __tmp_1.with_mut(|__v| std::mem::replace(__v, vec![0]));
            (*row.borrow_mut()).push(__a1)
        }
    };
    elem!(v.decay(), 0_usize)
        .with_mut(|__v: &mut Vec<Vec<Vec<i8>>>| __v.push(({ (*row.borrow()).clone() })));
    match (Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"def").to_c_bytes();
        __bytes.push(0);
        __bytes
    }))
    .as_pointer(),)
    {
        (__tmp_2,) => {
            let __a1 = __tmp_2.with_mut(|__v| std::mem::replace(__v, vec![0]));
            (*row.borrow_mut()).push(__a1)
        }
    };
    elem!(v.decay(), 1_usize)
        .with_mut(|__v: &mut Vec<Vec<Vec<i8>>>| __v.push(({ (*row.borrow()).clone() })));
    match (v.decay().offset(1_usize),) {
        (__tmp_3,) => {
            __tmp_3.with_mut(|__v: &mut Vec<Vec<Vec<i8>>>| __v.push(Vec::new()));
        }
    };
    match (
        match (v.decay().offset(1_usize),) {
            (__tmp_5,) => {
                let __n = (*__tmp_5.upgrade().deref()).len() - 1;
                __tmp_5.decay().offset((__n) as isize)
            }
        },
        Rc::new(RefCell::new({
            let mut r = ({
                (*match (v.decay().offset(0_usize),) {
                    (__tmp_7,) => __tmp_7.decay(),
                }
                .decay()
                .offset(1_usize)
                .upgrade()
                .deref())
                .clone()
            });
            r.pop();
            Ptr::<i8>::from_string_literal(b"x").with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        }))
        .as_pointer(),
    ) {
        (__tmp_4, __tmp_6) => {
            let __a1 = __tmp_6.with_mut(|__v| std::mem::replace(__v, vec![0]));
            __tmp_4.with_mut(|__v: &mut Vec<Vec<i8>>| __v.push(__a1))
        }
    };
    assert!(
        ({
            ((*match (v.decay().offset(0_usize),) {
                (__tmp_8,) => __tmp_8.decay(),
            }
            .upgrade()
            .deref())
            .len()
                == 2_usize)
        })
    );
    assert!(
        ({
            ((*match (v.decay().offset(1_usize),) {
                (__tmp_9,) => __tmp_9.decay(),
            }
            .upgrade()
            .deref())
            .len()
                == 3_usize)
                && (match (match (v.decay().offset(1_usize),) {
                    (__tmp_11,) => __tmp_11.decay(),
                }
                .decay()
                .offset(2_usize),)
                {
                    (__tmp_10,) => Ptr::<i8>::from_string_literal(b"def").with_c_str(|__s| {
                        (*__tmp_10.upgrade().deref())
                            [..(*__tmp_10.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    assert!(
        ({
            match (match (v.decay().offset(1_usize),) {
                (__tmp_13,) => {
                    let __n = (*__tmp_13.upgrade().deref()).len() - 1;
                    __tmp_13.decay().offset((__n) as isize)
                }
            }
            .decay()
            .offset(0_usize),)
            {
                (__tmp_12,) => Ptr::<i8>::from_string_literal(b"bcx").with_c_str(|__s| {
                    (*__tmp_12.upgrade().deref())
                        [..(*__tmp_12.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    let copy: Value<Vec<Vec<Vec<Vec<i8>>>>> = Rc::new(RefCell::new((*v.borrow()).clone()));
    match (
        match (copy.decay().offset(0_usize),) {
            (__tmp_15,) => __tmp_15.decay(),
        }
        .decay()
        .offset(0_usize),
        Rc::new(RefCell::new({
            let mut __bytes = Ptr::<i8>::from_string_literal(b"z").to_c_bytes();
            __bytes.push(0);
            __bytes
        }))
        .as_pointer(),
    ) {
        (__tmp_14, __tmp_16) => __tmp_14.with_mut(|__b0| {
            (*__b0) = __tmp_16.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }),
    };
    match (match (v.decay().offset(0_usize),) {
        (__tmp_18,) => __tmp_18.decay(),
    }
    .decay()
    .offset(1_usize),)
    {
        (__tmp_17,) => {
            if 0_usize >= (*__tmp_17.upgrade().deref()).len() - 1 {
                panic!("out of bounds access")
            }
            __tmp_17.decay().offset((0_usize) as isize)
        }
    }
    .write(('B' as i8));
    assert!(
        ({
            (match (match (v.decay().offset(0_usize),) {
                (__tmp_20,) => __tmp_20.decay(),
            }
            .decay()
            .offset(0_usize),)
            {
                (__tmp_19,) => Ptr::<i8>::from_string_literal(b"a").with_c_str(|__s| {
                    (*__tmp_19.upgrade().deref())
                        [..(*__tmp_19.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match (match (copy.decay().offset(0_usize),) {
                (__tmp_22,) => __tmp_22.decay(),
            }
            .decay()
            .offset(0_usize),)
            {
                (__tmp_21,) => Ptr::<i8>::from_string_literal(b"z").with_c_str(|__s| {
                    (*__tmp_21.upgrade().deref())
                        [..(*__tmp_21.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    assert!(
        ({
            (match (match (v.decay().offset(0_usize),) {
                (__tmp_24,) => __tmp_24.decay(),
            }
            .decay()
            .offset(1_usize),)
            {
                (__tmp_23,) => Ptr::<i8>::from_string_literal(b"Bc").with_c_str(|__s| {
                    (*__tmp_23.upgrade().deref())
                        [..(*__tmp_23.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match (match (copy.decay().offset(0_usize),) {
                (__tmp_26,) => __tmp_26.decay(),
            }
            .decay()
            .offset(1_usize),)
            {
                (__tmp_25,) => Ptr::<i8>::from_string_literal(b"bc").with_c_str(|__s| {
                    (*__tmp_25.upgrade().deref())
                        [..(*__tmp_25.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    elem!(v.decay(), 1_usize).with_mut(|__v: &mut Vec<Vec<Vec<i8>>>| __v.remove(0));
    assert!(
        ({
            match (match (v.decay().offset(1_usize),) {
                (__tmp_28,) => __tmp_28.decay(),
            }
            .decay()
            .offset(0_usize),)
            {
                (__tmp_27,) => Ptr::<i8>::from_string_literal(b"bcx").with_c_str(|__s| {
                    (*__tmp_27.upgrade().deref())
                        [..(*__tmp_27.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    assert!(
        ({
            ((*match (copy.decay().offset(1_usize),) {
                (__tmp_29,) => __tmp_29.decay(),
            }
            .upgrade()
            .deref())
            .len()
                == 3_usize)
        })
    );
    assert!(({ ((*row.borrow()).len() == 3_usize) }));
    let d: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    (*d.borrow_mut()).push(first);
    (*d.borrow_mut()).push(last);
    let r: Ptr<i32> = d.decay();
    r.write(5);
    let c: Ptr<i32> = {
        let __n = (*d.borrow()).len() - 1;
        d.decay().offset((__n) as isize)
    };
    assert!(((d.decay().read()) == 5) && ((c.read()) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
