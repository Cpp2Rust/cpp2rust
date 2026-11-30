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
thread_local!(
    pub static global_1: Value<u32> = Rc::new(RefCell::new(10_u32));
);
pub fn mutate_global_2() -> u32 {
    global_1.with(|rc| *rc.borrow_mut() = 20_u32);
    return 5_u32;
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub value: u32,
}
thread_local!(
    pub static holder_3: Value<Holder> = Rc::new(RefCell::new(Holder { value: 10_u32 }));
);
pub fn inspect_4(mut value: u32) -> u32 {
    return (value).wrapping_add({ holder_3.with(|rc| *rc.borrow()).value });
}
thread_local!(
    pub static selections_5: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(Record, ByteRepr, FnPtrArg, MoveCtor, MoveAssign)]
#[byte_size(8)]
pub struct Temp {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Option<Value<u32>>,
}
impl Temp {
    pub fn move_from(_a0: Ptr<Temp>) -> Self {
        Self {
            value: field!(_a0, value).with_mut(|__v: &mut Option<Value<u32>>| __v.take()),
        }
    }
}
impl Default for Temp {
    fn default() -> Self {
        {
            Temp {
                value: Some(Rc::new(RefCell::new((10 as u32)))),
            }
        }
    }
}
pub fn read_6(value: Ptr<u32>) -> i32 {
    return ((value.read()) as i32);
}
pub fn test_7() {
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
    let mut local: u32 = 10_u32;
    let mut scalar: u32 = ({
        local = { (local).wrapping_add(5_u32) };
        local
    });
    let mut element: u32 = ({
        a[(0) as usize] = { (a[(0) as usize]).wrapping_add(5_u32) };
        a[(0) as usize]
    });
    printf!(
        b"%d %d %d %d\n",
        (local as i32),
        (scalar as i32),
        (element as i32),
        (a[(0) as usize] as i32)
    );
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
pub fn test_8() {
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
    let mut local: i16 = 10_i16;
    let mut scalar: i16 = ({
        local = { ((local as i32) + 5) as i16 };
        local
    });
    let mut element: i16 = ({
        a[(0) as usize] = { ((a[(0) as usize] as i32) + 5) as i16 };
        a[(0) as usize]
    });
    printf!(
        b"%d %d %d %d\n",
        (local as i32),
        (scalar as i32),
        (element as i32),
        (a[(0) as usize] as i32)
    );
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
    ({ test_7() });
    ({ test_8() });
    {
        let __tmp_14: Value<Temp>;
        {
            match (
                { 5_u32 },
                &({
                    TempImpl::get(&{
                        __tmp_14 = Rc::new(RefCell::new(<Temp>::default()));
                        __tmp_14.as_pointer()
                    })
                }),
            ) {
                (__tmp_12, __tmp_13) => __tmp_13.with_mut(|__tmp_13| {
                    (*__tmp_13) = (((*__tmp_13) as u32).wrapping_add((__tmp_12 as u32))) as u32;
                }),
            }
        }
    };
    let mut temporary: u32 = {
        let __tmp_17: Value<Temp>;
        ({
            match (
                { 5_u32 },
                &(elem!(
                    ({
                        TempImpl::data(&{
                            __tmp_17 = Rc::new(RefCell::new(<Temp>::default()));
                            __tmp_17.as_pointer()
                        })
                    }),
                    0
                )),
            ) {
                (__tmp_15, __tmp_16) => __tmp_16.with_mut(|__tmp_16| {
                    (*__tmp_16) = (((*__tmp_16) as u32).wrapping_add((__tmp_15 as u32))) as u32;
                    (*__tmp_16).clone()
                }),
            }
        })
    };
    let mut read_result: i32 = {
        let __tmp_18: Value<Temp>;
        ({
            read_6(
                match (
                    { 99_u32 },
                    ({
                        TempImpl::get(&{
                            __tmp_18 = Rc::new(RefCell::new(<Temp>::default()));
                            __tmp_18.as_pointer()
                        })
                    }),
                ) {
                    (__tmp_20, __tmp_19) => {
                        __tmp_19.write(__tmp_20);
                        __tmp_19
                    }
                },
            )
        })
    };
    printf!(
        b"%d %u %u\n",
        read_result,
        temporary,
        selections_5.with(|rc| *rc.borrow())
    );
    let mut row: i32 = 0;
    let mut nested: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_22 = rows_0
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
            __tmp_22
        }) {
            (__tmp_21, __tmp_22) => __tmp_22.with_mut(|__tmp_22| {
                (*__tmp_22) = (((*__tmp_22) as u32).wrapping_add((__tmp_21 as u32))) as u32;
                (*__tmp_22).clone()
            }),
        }
    });
    let mut global_result: u32 = ({
        let __tmp_23 = ({ mutate_global_2() });
        {
            let rhs_0 =
                ((global_1.with(|rc| *rc.borrow()) as u32).wrapping_add((__tmp_23 as u32))) as u32;
            global_1.with(|rc| *rc.borrow_mut() = rhs_0);
            global_1.with(|rc| *rc.borrow())
        }
    });
    printf!(b"%u %u\n", global_result, global_1.with(|rc| *rc.borrow()));
    printf!(
        b"%u\n",
        ({
            inspect_4({
                match (
                    { ({ mutate_global_2() }) },
                    &mut ((*holder_3.with(Value::clone).borrow_mut()).value),
                ) {
                    (__tmp_24, __tmp_25) => {
                        (*__tmp_25) = (((*__tmp_25) as u32).wrapping_add((__tmp_24 as u32))) as u32;
                        (*__tmp_25).clone()
                    }
                }
            })
        })
    );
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
    let mut slots: [Slot_9; 2] = [
        Slot_9 {
            value: index.as_pointer(),
        },
        Slot_9 {
            value: other.as_pointer(),
        },
    ];
    let mut member: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_27 = (slots[(*index.borrow()) as usize].value).clone();
            __tmp_27
        }) {
            (__tmp_26, __tmp_27) => __tmp_27.with_mut(|__tmp_27| {
                (*__tmp_27) = (((*__tmp_27) as u32).wrapping_add((__tmp_26 as u32))) as u32;
                (*__tmp_27).clone()
            }),
        }
    });
    printf!(b"%u %u %u\n", (*index.borrow()), (*other.borrow()), member);
    (*index.borrow_mut()) = 0_u32;
    let __rhs = ({
        match ({ 1_u32 }, {
            let __tmp_29 = (slots[(*index.borrow()) as usize].value).clone();
            __tmp_29
        }) {
            (__tmp_28, __tmp_29) => __tmp_29.with_mut(|__tmp_29| {
                (*__tmp_29) = __tmp_28;
                (*__tmp_29).clone()
            }),
        }
    });
    member = __rhs;
    printf!(b"%u %u %u\n", (*index.borrow()), (*other.borrow()), member);
    let first: Value<Index_10> = Rc::new(RefCell::new(Index_10 { value: 0_u32 }));
    let second: Value<Index_10> = Rc::new(RefCell::new(Index_10 { value: 77_u32 }));
    let mut groups: [Group_11; 2] = [
        Group_11 {
            ref_: first.as_pointer(),
        },
        Group_11 {
            ref_: second.as_pointer(),
        },
    ];
    member = ({
        match ({ 1_u32 }, {
            let __tmp_31 =
                (field!(groups[({ (*first.borrow()).value }) as usize].ref_, value)).clone();
            __tmp_31
        }) {
            (__tmp_30, __tmp_31) => __tmp_31.with_mut(|__tmp_31| {
                (*__tmp_31) = (((*__tmp_31) as u32).wrapping_add((__tmp_30 as u32))) as u32;
                (*__tmp_31).clone()
            }),
        }
    });
    printf!(
        b"%u %u %u\n",
        { (*first.borrow()).value },
        { (*second.borrow()).value },
        member
    );
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2])));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay().offset((1) as isize)));
    let mut j: i32 = 0;
    let mut q: Ptr<i32> = ({
        match (
            { 1 },
            &((p.as_pointer()).offset((j.postfix_inc()) as isize)),
        ) {
            (__tmp_32, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33) = (*__tmp_33).offset(-(__tmp_32 as isize));
                (*__tmp_33).clone()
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
            (__tmp_34, __tmp_35) => {
                (*__tmp_35) = (((*__tmp_35) as u32).wrapping_add((__tmp_34 as u32))) as u32;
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
            (__tmp_36, __tmp_37) => {
                (*__tmp_37) = (((*__tmp_37) as u32).wrapping_add((__tmp_36 as u32))) as u32;
            }
        }
    };
    printf!(b"%u\n", (*captured.borrow()));
    let outer: Value<i16> = Rc::new(RefCell::new(10_i16));
    let ptr: Value<Ptr<i16>> = Rc::new(RefCell::new((outer.as_pointer())));
    let update: Value<FnPtr<fn() -> i16>> = Rc::new(RefCell::new(lambda!(
        {
            let outer: Ptr<i16> = outer.as_pointer();
            let ptr: Ptr<Ptr<i16>> = ptr.as_pointer();
        },
        || -> i16 {
            return ({
                match (
                    {
                        {
                            (ptr.read()).write((-1_i32 as i16));
                            0.5_f64
                        }
                    },
                    &(outer),
                ) {
                    (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                        (*__tmp_39) = (((*__tmp_39) as f64) + (__tmp_38 as f64)) as i16;
                        (*__tmp_39).clone()
                    }),
                }
            });
        }
    )));
    let mut updated: i32 = (({ (*update.borrow()).call() }) as i32);
    printf!(b"%d %d\n", updated, ((*outer.borrow()) as i32));
    let mut flags: [bool; 1] = [false];
    let mut i: i32 = 0;
    let mut result: bool = ({
        match ({ 0.5_f64 }, &mut (flags[(i.postfix_inc()) as usize])) {
            (__tmp_40, __tmp_41) => {
                (*__tmp_41) = (((*__tmp_41) as u8 as f64) + (__tmp_40 as f64)) != 0.0;
                (*__tmp_41).clone()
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
    let v: Value<u32> = Rc::new(RefCell::new(
        ({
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
                (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                    (*__tmp_43) = (((*__tmp_43) as u32).wrapping_add((__tmp_42 as u32))) as u32;
                    (*__tmp_43).clone()
                }),
            }
        }),
    ));
    printf!(
        b"%d %u %u %u\n",
        i,
        (*v.borrow()),
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut target: Ptr<u32> = (v.as_pointer());
    let mut comma: u32 = ({
        match (
            { 1_u32 },
            &({
                i.prefix_inc();
                (target).clone()
            }),
        ) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45) = (((*__tmp_45) as u32).wrapping_add((__tmp_44 as u32))) as u32;
                (*__tmp_45).clone()
            }),
        }
    });
    printf!(b"%d %u %u\n", i, comma, (target.read()));
    0
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_9 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct Index_10 {
    #[offset(0)]
    pub value: u32,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Group_11 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_10>,
}
pub trait TempImpl {
    fn get(&self) -> Ptr<u32>;
    fn data(&self) -> Ptr<u32>;
    fn move_assign(&self, _a0: Ptr<Temp>) -> Ptr<Temp>;
}
impl TempImpl for Ptr<Temp> {
    fn get(&self) -> Ptr<u32> {
        (*selections_5.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).with(|__s| __s.value.clone()).as_pointer();
    }
    fn data(&self) -> Ptr<u32> {
        (*selections_5.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).with(|__s| __s.value.clone()).as_pointer();
    }
    fn move_assign(&self, _a0: Ptr<Temp>) -> Ptr<Temp> {
        field!((*self), value).with_mut(|__b0| {
            (*__b0) = field!(_a0, value).with_mut(|__v: &mut Option<Value<u32>>| __v.take());
        });
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = rows_0.with(|_| ());
    let _ = global_1.with(|_| ());
    let _ = holder_3.with(|_| ());
    let _ = selections_5.with(|_| ());
}
