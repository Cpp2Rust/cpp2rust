extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static rows_0: Value<Box<[Box<[u32]>]>> = Rc::new(RefCell::new(Box::new([
        Box::new([0_u32, 10_u32]),
        Box::new([20_u32, 30_u32]),
    ])));
);
pub fn test_1() {
    let mut a: [u32; 4] = [10_u32, 20_u32, 30_u32, 40_u32];
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_0, __tmp_1) => {
                (*__tmp_1) = (((*__tmp_1) as u32).wrapping_add((__tmp_0 as u32))) as u32;
            }
        }
    };
    let mut compound: u32 = ({
        match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (((*__tmp_3) as u32).wrapping_add((__tmp_2 as u32))) as u32;
                (*__tmp_3).clone()
            }
        }
    });
    let mut assigned: u32 = ({
        match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = __tmp_4;
                (*__tmp_5).clone()
            }
        }
    });
    printf!(
        b"%d %d %d: %d %d %d %d\n",
        i,
        (compound as i32),
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
        (a[(2) as usize] as i32),
        (a[(3) as usize] as i32)
    );
}
pub fn test_2() {
    let mut a: [i16; 4] = [10_i16, 20_i16, 30_i16, 40_i16];
    let mut i: i32 = 0;
    {
        match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_7) = (((*__tmp_7) as i32) + (__tmp_6 as i32)) as i16;
            }
        }
    };
    let mut compound: i16 = ({
        match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_8, __tmp_9) => {
                (*__tmp_9) = (((*__tmp_9) as i32) + (__tmp_8 as i32)) as i16;
                (*__tmp_9).clone()
            }
        }
    });
    let mut assigned: i16 = ({
        match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_10, __tmp_11) => {
                (*__tmp_11) = __tmp_10;
                (*__tmp_11).clone()
            }
        }
    });
    printf!(
        b"%d %d %d: %d %d %d %d\n",
        i,
        (compound as i32),
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
        (a[(2) as usize] as i32),
        (a[(3) as usize] as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    let mut row: i32 = 0;
    let mut nested: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_13 = rows_0
                .with(|v| v.decay())
                .offset(
                    ({
                        let __idx0 = (row.postfix_inc()) as usize;
                        let __idx1 = (0) as usize;
                        rows_0.with(|rc| rc.borrow()[__idx0][__idx1])
                    }),
                )
                .decay()
                .offset(0);
            __tmp_13
        }) {
            (__tmp_12, __tmp_13) => __tmp_13.with_mut(|__tmp_13| {
                (*__tmp_13) = (((*__tmp_13) as u32).wrapping_add((__tmp_12 as u32))) as u32;
                (*__tmp_13).clone()
            }),
        }
    });
    printf!(
        b"%d %u %u\n",
        row,
        nested,
        ({
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            rows_0.with(|rc| rc.borrow()[__idx0][__idx1])
        })
    );
    let index: Value<u32> = Rc::new(RefCell::new(0_u32));
    let other: Value<u32> = Rc::new(RefCell::new(77_u32));
    let mut slots: [Slot_3; 2] = [
        Slot_3 {
            value: index.as_pointer(),
        },
        Slot_3 {
            value: other.as_pointer(),
        },
    ];
    let mut member: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_15 = (slots[(*index.borrow()) as usize].value).clone();
            __tmp_15
        }) {
            (__tmp_14, __tmp_15) => __tmp_15.with_mut(|__tmp_15| {
                (*__tmp_15) = (((*__tmp_15) as u32).wrapping_add((__tmp_14 as u32))) as u32;
                (*__tmp_15).clone()
            }),
        }
    });
    printf!(b"%u %u %u\n", (*index.borrow()), (*other.borrow()), member);
    (*index.borrow_mut()) = 0_u32;
    let __rhs = ({
        match ({ 1_u32 }, {
            let __tmp_17 = (slots[(*index.borrow()) as usize].value).clone();
            __tmp_17
        }) {
            (__tmp_16, __tmp_17) => __tmp_17.with_mut(|__tmp_17| {
                (*__tmp_17) = __tmp_16;
                (*__tmp_17).clone()
            }),
        }
    });
    member = __rhs;
    printf!(b"%u %u %u\n", (*index.borrow()), (*other.borrow()), member);
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2])));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay().offset((1) as isize)));
    let mut j: i32 = 0;
    let mut q: Ptr<i32> = ({
        match (
            { 1 },
            &((p.as_pointer()).offset((j.postfix_inc()) as isize)),
        ) {
            (__tmp_18, __tmp_19) => __tmp_19.with_mut(|__tmp_19| {
                (*__tmp_19) = (*__tmp_19).offset(-(__tmp_18 as isize));
                (*__tmp_19).clone()
            }),
        }
    });
    printf!(
        b"%d %d %d\n",
        j,
        (({ (*p.borrow()).clone() } == { values.decay() }) as i32),
        (({ (q).clone() } == { values.decay() }) as i32)
    );
    let x: Value<u32> = Rc::new(RefCell::new(10_u32));
    let alias: Value<Ptr<u32>> = Rc::new(RefCell::new((x.as_pointer())));
    let mutate: Value<FnPtr<fn() -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let alias: Value<Ptr<u32>> = Rc::new(RefCell::new((*alias.borrow()).clone()));
        },
        || -> u32 {
            (*alias.borrow()).write(20_u32);
            return 5_u32;
        }
    )));
    {
        match (
            { ({ (*mutate.borrow()).call() }).clone() },
            &mut (*x.borrow_mut()),
        ) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = (((*__tmp_21) as u32).wrapping_add((__tmp_20 as u32))) as u32;
            }
        }
    };
    printf!(b"%u\n", (*x.borrow()));
    let captured: Value<u32> = Rc::new(RefCell::new(10_u32));
    let change: Value<FnPtr<fn() -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: Ptr<u32> = captured.as_pointer();
        },
        || -> u32 {
            captured.write(20_u32);
            return 5_u32;
        }
    )));
    {
        match (
            { ({ (*change.borrow()).call() }).clone() },
            &mut (*captured.borrow_mut()),
        ) {
            (__tmp_22, __tmp_23) => {
                (*__tmp_23) = (((*__tmp_23) as u32).wrapping_add((__tmp_22 as u32))) as u32;
            }
        }
    };
    printf!(b"%u\n", (*captured.borrow()));
    let mut flags: [bool; 1] = [false];
    let mut i: i32 = 0;
    let mut result: bool = ({
        match ({ 0.5_f64 }, &mut (flags[(i.postfix_inc()) as usize])) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = (((*__tmp_25) as u8 as f64) + (__tmp_24 as f64)) != 0.0;
                (*__tmp_25).clone()
            }
        }
    });
    printf!(
        b"%d %d %d\n",
        i,
        (result as i32),
        (flags[(0) as usize] as i32)
    );
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
    let ref_: Ptr<u32> = a.decay();
    i = 0;
    let mut v: u32 = ({
        match (
            { 5_u32 },
            &(elem!(
                {
                    i.prefix_inc();
                    (ref_).clone()
                },
                0
            )),
        ) {
            (__tmp_26, __tmp_27) => __tmp_27.with_mut(|__tmp_27| {
                (*__tmp_27) = (((*__tmp_27) as u32).wrapping_add((__tmp_26 as u32))) as u32;
                (*__tmp_27).clone()
            }),
        }
    });
    printf!(
        b"%d %u %u %u\n",
        i,
        v,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    0
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_3 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
pub fn __cpp2rust_init_globals() {
    let _ = rows_0.with(|_| ());
}
