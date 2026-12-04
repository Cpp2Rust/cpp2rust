extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static g_byte_dtors_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static g_byte_sum_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Byte {
    #[offset(0)]
    pub v: u8,
}
impl DefaultConstructible for Byte {
    fn default_constructor(this: Ptr<Self>) {
        field!(this, v).write(7_u8);
    }
}
impl Destructible for Byte {
    fn destroy(this: Ptr<Self>) {
        (*g_byte_dtors_0.with(Value::clone).borrow_mut()).prefix_inc();
        g_byte_sum_1.with(|rc| *rc.borrow_mut() += (this.with(|__s| __s.v) as i32));
    }
}
thread_local!(
    pub static g_next_id_2: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static g_log_3: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static g_log_len_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Small {
    #[offset(0)]
    pub id: i32,
}
impl DefaultConstructible for Small {
    fn default_constructor(this: Ptr<Self>) {
        field!(this, id).write((*g_next_id_2.with(Value::clone).borrow_mut()).postfix_inc());
    }
}
impl Destructible for Small {
    fn destroy(this: Ptr<Self>) {
        (*g_log_3.with(Value::clone).borrow_mut())
            [((*g_log_len_4.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
thread_local!(
    pub static g_empty_ctors_5: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static g_empty_dtors_6: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Empty {}
impl DefaultConstructible for Empty {
    fn default_constructor(this: Ptr<Self>) {
        (*g_empty_ctors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Empty {
    fn destroy(this: Ptr<Self>) {
        (*g_empty_dtors_6.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(24)]
pub struct WithVec {
    #[offset(0)]
    #[byte_size(24)]
    pub items: Vec<i32>,
}
impl WithVec {
    pub fn first(this: Ptr<Self>) -> i32 {
        return (vec_elem!(this, items, 0_usize).read());
    }
}
impl DefaultConstructible for WithVec {
    fn default_constructor(this: Ptr<Self>) {
        field!(this, items).write(Vec::new());
        ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(42));
            MoveConstructible::push_moved(
                &field_ref!(this, items).as_pointer(),
                __tmp_0.as_pointer(),
            )
        });
    }
}
impl Default for WithVec {
    fn default() -> Self {
        {
            {
                let __v: Value<WithVec> = Rc::new(RefCell::new(<WithVec>::zero_init()));
                DefaultConstructible::default_constructor(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn check_and_delete_7(mut p: Ptr<i32>) -> bool {
    let mut ok: bool = !((p).is_null());
    p.delete();
    return ok;
}
pub fn get_u_after_delete_8(
    u: Ptr<Option<Value<Box<[i32]>>>>,
    mut raw_: Ptr<i32>,
) -> Ptr<Option<Value<Box<[i32]>>>> {
    raw_.delete();
    return (u).clone();
}
pub fn size_from_delete_9(mut p: Ptr<i32>) -> i32 {
    let mut n: i32 = (elem!(p, 0).read());
    p.delete();
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut b1: Ptr<Byte> = Ptr::alloc_array(
        (0..1_usize)
            .map(|_| <Byte>::default_constructed())
            .collect::<Box<[Byte]>>(),
    );
    {
        let __p = b1;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!((g_byte_dtors_0.with(|rc| *rc.borrow()) == 1));
    assert!((g_byte_sum_1.with(|rc| *rc.borrow()) == 7));
    let mut b3: Ptr<Byte> = Ptr::alloc_array(
        (0..3_usize)
            .map(|_| <Byte>::default_constructed())
            .collect::<Box<[Byte]>>(),
    );
    {
        let __p = b3;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!((g_byte_dtors_0.with(|rc| *rc.borrow()) == 4));
    assert!((g_byte_sum_1.with(|rc| *rc.borrow()) == 28));
    let mut z1: Ptr<i32> = Ptr::alloc_array((0..0_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    let mut z2: Ptr<i32> = Ptr::alloc_array((0..0_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    assert!(((!((z1).is_null())) && (!((z2).is_null()))) && ({ (z1).clone() } != { (z2).clone() }));
    z1.delete();
    z2.delete();
    let mut zs: Ptr<Small> = Ptr::alloc_array(
        (0..0_usize)
            .map(|_| <Small>::default_constructed())
            .collect::<Box<[Small]>>(),
    );
    assert!(!((zs).is_null()));
    {
        let __p = zs;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        (g_next_id_2.with(|rc| *rc.borrow()) == 1) && (g_log_len_4.with(|rc| *rc.borrow()) == 0)
    );
    let mut np: Ptr<Small> = Ptr::<Small>::null();
    {
        let __p = np;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!((g_log_len_4.with(|rc| *rc.borrow()) == 0));
    let mut s1: Ptr<Small> = Ptr::alloc_array(
        (0..1_usize)
            .map(|_| <Small>::default_constructed())
            .collect::<Box<[Small]>>(),
    );
    {
        let __p = s1;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    let mut s3: Ptr<Small> = Ptr::alloc_array(
        (0..3_usize)
            .map(|_| <Small>::default_constructed())
            .collect::<Box<[Small]>>(),
    );
    {
        let __p = s3;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!((g_log_len_4.with(|rc| *rc.borrow()) == 4));
    assert!(
        (((({
            let __idx0 = (0) as usize;
            g_log_3.with(|rc| rc.borrow()[__idx0])
        }) == 1)
            && (({
                let __idx0 = (1) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 4))
            && (({
                let __idx0 = (2) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 3))
            && (({
                let __idx0 = (3) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    let mut e0: Ptr<Empty> = Ptr::alloc_array(
        (0..0_usize)
            .map(|_| <Empty>::default_constructed())
            .collect::<Box<[Empty]>>(),
    );
    {
        let __p = e0;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        (g_empty_ctors_5.with(|rc| *rc.borrow()) == 0)
            && (g_empty_dtors_6.with(|rc| *rc.borrow()) == 0)
    );
    let mut e4: Ptr<Empty> = Ptr::alloc_array(
        (0..4_usize)
            .map(|_| <Empty>::default_constructed())
            .collect::<Box<[Empty]>>(),
    );
    {
        let __p = e4;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        (g_empty_ctors_5.with(|rc| *rc.borrow()) == 4)
            && (g_empty_dtors_6.with(|rc| *rc.borrow()) == 4)
    );
    let mut cs: Ptr<Small> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <Small>::default_constructed())
            .collect::<Box<[Small]>>(),
    );
    {
        let __p = cs;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        ((g_log_len_4.with(|rc| *rc.borrow()) == 6)
            && (({
                let __idx0 = (4) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 6))
            && (({
                let __idx0 = (5) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
    let mut a2d: Ptr<Box<[Small]>> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| {
                (0..2)
                    .map(|_| <Small>::default_constructed())
                    .collect::<Box<[Small]>>()
            })
            .collect::<Box<[Box<[Small]>]>>(),
    );
    {
        let __p = a2d;
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        ((((g_log_len_4.with(|rc| *rc.borrow()) == 10)
            && (({
                let __idx0 = (6) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 10))
            && (({
                let __idx0 = (7) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 9))
            && (({
                let __idx0 = (8) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 8))
            && (({
                let __idx0 = (9) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 7)
    );
    let mut wv: Ptr<WithVec> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <WithVec>::default())
            .collect::<Box<[WithVec]>>(),
    );
    assert!(
        (({ WithVec::first(wv.offset((0) as isize),) }) == 42)
            && (({ WithVec::first(wv.offset((1) as isize),) }) == 42)
    );
    wv.delete();
    let mut ap: Ptr<i32> = Ptr::<i32>::null();
    ap = Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    elem!(ap, 2).write(9);
    assert!(((elem!(ap, 2).read()) == 9));
    ap.delete();
    {
        let __p = (Ptr::alloc_array(
            (0..1_usize)
                .map(|_| <Small>::default_constructed())
                .collect::<Box<[Small]>>(),
        ));
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    assert!(
        (g_log_len_4.with(|rc| *rc.borrow()) == 11)
            && (({
                let __idx0 = (10) as usize;
                g_log_3.with(|rc| rc.borrow()[__idx0])
            }) == 11)
    );
    let mut ci: Ptr<i32> = Ptr::alloc_array(Box::new([10, 20, 0_i32, 0_i32]));
    assert!(
        ((((elem!(ci, 0).read()) == 10) && ((elem!(ci, 1).read()) == 20))
            && ((elem!(ci, 2).read()) == 0))
            && ((elem!(ci, 3).read()) == 0)
    );
    ci.delete();
    let mut cond: bool = true;
    let u1: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        if cond {
            Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        } else {
            Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        }
        .to_owned_opt(),
    ));
    ({ (*u1.borrow()).decay().offset(1_usize) }).write(17);
    assert!(((({ (*u1.borrow()).decay().offset(1_usize) }).read()) == 17));
    u1.as_pointer().write(
        if !(cond) {
            Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        } else {
            Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        }
        .to_owned_opt(),
    );
    ({ (*u1.borrow()).decay().offset(2_usize) }).write(29);
    assert!(((({ (*u1.borrow()).decay().offset(2_usize) }).read()) == 29));
    let mut u2: Option<Value<Box<[i32]>>> = if ({
        check_and_delete_7(Ptr::alloc_array(
            (0..1_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
        ))
    }) {
        Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    } else {
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    }
    .to_owned_opt();
    u2.decay().offset(0_usize).write(31);
    assert!(((u2.decay().offset(0_usize).read()) == 31));
    let mut u3: Option<Value<Box<[i32]>>> =
        Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
            .reinterpret_cast::<i32>()
            .to_owned_opt();
    u3.decay().offset(1_usize).write(41);
    assert!(((u3.decay().offset(1_usize).read()) == 41));
    let mut u4: Option<Value<Box<[i32]>>> =
        Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
            .reinterpret_cast::<i32>()
            .to_owned_opt();
    u4.decay().offset(0_usize).write(53);
    assert!(((u4.decay().offset(0_usize).read()) == 53));
    let mut u5: Option<Value<Box<[i32]>>> = Ptr::alloc_array(Box::new([11, 22])).to_owned_opt();
    assert!(
        ((u5.decay().offset(0_usize).read()) == 11) && ((u5.decay().offset(1_usize).read()) == 22)
    );
    let u6: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array(Box::new([3, 4])).to_owned_opt(),
    ));
    assert!(
        ((({ (*u6.borrow()).decay().offset(0_usize) }).read()) == 3)
            && ((({ (*u6.borrow()).decay().offset(1_usize) }).read()) == 4)
    );
    u6.as_pointer()
        .write(Ptr::alloc_array(Box::new([7, 8])).to_owned_opt());
    assert!(
        ((({ (*u6.borrow()).decay().offset(0_usize) }).read()) == 7)
            && ((({ (*u6.borrow()).decay().offset(1_usize) }).read()) == 8)
    );
    let mut u7: Option<Value<Box<[i32]>>> = Ptr::alloc_array(Box::new([5, 6])).to_owned_opt();
    assert!(
        ((u7.decay().offset(0_usize).read()) == 5) && ((u7.decay().offset(1_usize).read()) == 6)
    );
    let u8: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    ));
    ({ (*u8.borrow()).decay().offset(2_usize) }).write(61);
    assert!(((({ (*u8.borrow()).decay().offset(2_usize) }).read()) == 61));
    u8.as_pointer()
        .write(Ptr::alloc_array(Box::new([62, 63])).to_owned_opt());
    assert!(
        ((({ (*u8.borrow()).decay().offset(0_usize) }).read()) == 62)
            && ((({ (*u8.borrow()).decay().offset(1_usize) }).read()) == 63)
    );
    let u9: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    ));
    ({ (*u9.borrow()).decay().offset(1_usize) }).write(71);
    assert!(((({ (*u9.borrow()).decay().offset(1_usize) }).read()) == 71));
    u9.as_pointer().write(
        Ptr::alloc_array((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    );
    ({ (*u9.borrow()).decay().offset(1_usize) }).write(72);
    assert!(((({ (*u9.borrow()).decay().offset(1_usize) }).read()) == 72));
    let u10: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        {
            let mut tmp: Ptr<i32> =
                Ptr::alloc_array((0..1_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
            elem!(tmp, 0).write(3);
            let mut n: i32 = (elem!(tmp, 0).read());
            tmp.delete();
            Ptr::alloc_array((0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>())
        }
        .to_owned_opt(),
    ));
    ({ (*u10.borrow()).decay().offset(2_usize) }).write(81);
    assert!(((({ (*u10.borrow()).decay().offset(2_usize) }).read()) == 81));
    u10.as_pointer().write(
        {
            let mut n: i32 = 4;
            Ptr::alloc_array((0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>())
        }
        .to_owned_opt(),
    );
    ({ (*u10.borrow()).decay().offset(3_usize) }).write(82);
    assert!(((({ (*u10.borrow()).decay().offset(3_usize) }).read()) == 82));
    ({
        get_u_after_delete_8(
            u10.as_pointer(),
            Ptr::alloc_array((0..1_usize).map(|_| 0_i32).collect::<Box<[i32]>>()),
        )
    })
    .write(Ptr::alloc_array(Box::new([91, 92, 93])).to_owned_opt());
    assert!(
        ((({ (*u10.borrow()).decay().offset(0_usize) }).read()) == 91)
            && ((({ (*u10.borrow()).decay().offset(2_usize) }).read()) == 93)
    );
    let mut u11: Option<Value<Box<[i32]>>> = Ptr::alloc_array(
        (0..(({ size_from_delete_9(Ptr::alloc_array(Box::new([3]))) }) as usize))
            .map(|_| 0_i32)
            .collect::<Box<[i32]>>(),
    )
    .to_owned_opt();
    u11.decay().offset(2_usize).write(99);
    assert!(((u11.decay().offset(2_usize).read()) == 99));
    let vec_u: Value<Vec<Option<Value<Box<[i32]>>>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_1 = {
            Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt()
        };
        (*vec_u.borrow_mut()).push(__tmp_1);
    };
    ({ (*vec_u.borrow())[0_usize].decay().offset(2_usize) }).write(101);
    assert!(((({ (*vec_u.borrow())[0_usize].decay().offset(2_usize) }).read()) == 101));
    let deq_u: Value<Vec<Option<Value<Box<[i32]>>>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_2 = {
            Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt()
        };
        (*deq_u.borrow_mut()).push(__tmp_2);
    };
    ({ (*deq_u.decay().upgrade().deref()).decay().offset(2_usize) }).write(102);
    assert!(((({ (*deq_u.decay().upgrade().deref()).decay().offset(2_usize) }).read()) == 102));
    let pair_u: Value<(Value<i32>, Value<Option<Value<Box<[i32]>>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(
            Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
        )),
    )));
    ({ (*(*pair_u.borrow()).1.borrow()).decay().offset(2_usize) }).write(103);
    assert!(((({ (*(*pair_u.borrow()).1.borrow()).decay().offset(2_usize) }).read()) == 103));
    let u12: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    ));
    ({ (*u12.borrow()).decay().offset(2_usize) }).write(104);
    assert!(((({ (*u12.borrow()).decay().offset(2_usize) }).read()) == 104));
    u12.as_pointer().write(
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    );
    ({ (*u12.borrow()).decay().offset(2_usize) }).write(105);
    assert!(((({ (*u12.borrow()).decay().offset(2_usize) }).read()) == 105));
    let mut u13: Option<Value<Box<[i32]>>> =
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt();
    u13.decay().offset(1_usize).write(106);
    assert!(((u13.decay().offset(1_usize).read()) == 106));
    let mut u14: Option<Value<Box<[i32]>>> = if cond {
        Ptr::alloc_array(Box::new([107, 108]))
    } else {
        Ptr::alloc_array(Box::new([109, 110]))
    }
    .to_owned_opt();
    assert!(
        ((u14.decay().offset(0_usize).read()) == 107)
            && ((u14.decay().offset(1_usize).read()) == 108)
    );
    let mut u15: Option<Value<Box<[i32]>>> = Ptr::alloc_array(Box::new([111, 112])).to_owned_opt();
    assert!(
        ((u15.decay().offset(0_usize).read()) == 111)
            && ((u15.decay().offset(1_usize).read()) == 112)
    );
    let mut u16: Option<Value<Box<[i32]>>> = Ptr::alloc_array(Box::new([113, 114])).to_owned_opt();
    assert!(
        ((u16.decay().offset(0_usize).read()) == 113)
            && ((u16.decay().offset(1_usize).read()) == 114)
    );
    let mut u17: Option<Value<Box<[i32]>>> = Ptr::alloc_array(Box::new([115, 116])).to_owned_opt();
    assert!(
        ((u17.decay().offset(0_usize).read()) == 115)
            && ((u17.decay().offset(1_usize).read()) == 116)
    );
    let mut u18: Option<Value<Box<[i32]>>> =
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt();
    u18.decay().offset(2_usize).write(117);
    assert!(((u18.decay().offset(2_usize).read()) == 117));
    let mut u19: Option<Value<Box<[Ptr<i32>]>>> = Ptr::alloc_array(Box::new([
        Ptr::alloc_array(Box::new([1, 2, 3])),
        Ptr::alloc_array(Box::new([4, 5])),
    ]))
    .to_owned_opt();
    assert!(
        ((elem!((u19.decay().offset(0_usize).read()), 2).read()) == 3)
            && ((elem!((u19.decay().offset(1_usize).read()), 1).read()) == 5)
    );
    (u19.decay().offset(0_usize).read()).delete();
    (u19.decay().offset(1_usize).read()).delete();
    printf!(b"ok\n");
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = g_byte_dtors_0.with(|_| ());
    let _ = g_byte_sum_1.with(|_| ());
    let _ = g_next_id_2.with(|_| ());
    let _ = g_log_3.with(|_| ());
    let _ = g_log_len_4.with(|_| ());
    let _ = g_empty_ctors_5.with(|_| ());
    let _ = g_empty_dtors_6.with(|_| ());
}
