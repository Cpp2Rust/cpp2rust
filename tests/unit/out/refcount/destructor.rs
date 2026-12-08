extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static global_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct S {}
impl Destructible for S {
    fn destroy(this: Ptr<Self>) {
        (*global_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Defaulted {
    #[offset(0)]
    #[byte_size(1)]
    #[destroy]
    pub s: S,
}
impl IsNothrowMoveConstructible for Defaulted {
    type Type = TrueType;
}
impl IsCopyConstructible for Defaulted {
    type Type = TrueType;
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct Middle {
    #[offset(0)]
    #[byte_size(1)]
    #[destroy]
    pub s: S,
}
impl IsNothrowMoveConstructible for Middle {
    type Type = TrueType;
}
impl IsCopyConstructible for Middle {
    type Type = TrueType;
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(1)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(1)]
    #[destroy]
    pub m: Middle,
}
impl IsNothrowMoveConstructible for Outer {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer {
    type Type = TrueType;
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(3)]
pub struct ArrayMember {
    #[offset(0)]
    #[byte_size(3)]
    #[array_len(3)]
    #[destroy]
    pub items: Box<[S]>,
}
impl IsNothrowMoveConstructible for ArrayMember {
    type Type = TrueType;
}
impl IsCopyConstructible for ArrayMember {
    type Type = TrueType;
}
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct EmptyBody {
    #[offset(0)]
    #[byte_size(1)]
    pub s: S,
}
impl Destructible for EmptyBody {
    fn destroy(this: Ptr<Self>) {
        Destructible::destroy(field_ptr!(this, s));
    }
}
impl IsNothrowMoveConstructible for EmptyBody {
    type Type = TrueType;
}
impl IsCopyConstructible for EmptyBody {
    type Type = TrueType;
}
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Templated_char_ {
    #[offset(0)]
    pub v: i8,
}
impl Destructible for Templated_char_ {
    fn destroy(this: Ptr<Self>) {
        global_0.with(|rc| {
            *rc.borrow_mut() = {
                ((global_0.with(|rc| *rc.borrow()) as usize)
                    .wrapping_add((::std::mem::size_of::<i8>() as usize))) as i32
            }
        });
    }
}
impl IsNothrowMoveConstructible for Templated_char_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Templated_char_ {
    type Type = TrueType;
}
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Templated_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for Templated_int_ {
    fn destroy(this: Ptr<Self>) {
        global_0.with(|rc| {
            *rc.borrow_mut() = {
                ((global_0.with(|rc| *rc.borrow()) as usize)
                    .wrapping_add((::std::mem::size_of::<i32>() as usize))) as i32
            }
        });
    }
}
impl IsNothrowMoveConstructible for Templated_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Templated_int_ {
    type Type = TrueType;
}
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Copied {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for Copied {
    fn destroy(this: Ptr<Self>) {
        (*global_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
impl IsNothrowMoveConstructible for Copied {
    type Type = TrueType;
}
impl IsCopyConstructible for Copied {
    type Type = TrueType;
}
thread_local!(
    pub static order_1: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static order_count_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tagged {
    #[offset(0)]
    pub tag: i32,
}
impl Destructible for Tagged {
    fn destroy(this: Ptr<Self>) {
        (*order_1.with(Value::clone).borrow_mut())
            [((*order_count_2.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.tag);
    }
}
impl IsNothrowMoveConstructible for Tagged {
    type Type = TrueType;
}
impl IsCopyConstructible for Tagged {
    type Type = TrueType;
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(20)]
pub struct Ordered {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub first: Tagged,
    #[offset(4)]
    pub dummy1: i32,
    #[offset(8)]
    #[byte_size(4)]
    #[destroy]
    pub second: Tagged,
    #[offset(12)]
    pub dummy2: i32,
    #[offset(16)]
    #[byte_size(4)]
    #[destroy]
    pub third: Tagged,
}
impl IsNothrowMoveConstructible for Ordered {
    type Type = TrueType;
}
impl IsCopyConstructible for Ordered {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let s: Value<S> = Rc::new(RefCell::new(<S>::default()));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 1));
    {
        let s: Value<S> = Rc::new(RefCell::new(<S>::default()));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 2));
    {
        let d: Value<Defaulted> = Rc::new(RefCell::new(<Defaulted>::default()));
        let _dtor_d =
            std::mem::DropGuard::new(d.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 3));
    {
        let o: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
        let _dtor_o =
            std::mem::DropGuard::new(o.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 4));
    {
        let am: Value<ArrayMember> = Rc::new(RefCell::new(<ArrayMember>::default()));
        let _dtor_am =
            std::mem::DropGuard::new(am.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 7));
    {
        let e: Value<EmptyBody> = Rc::new(RefCell::new(<EmptyBody>::default()));
        let _dtor_e =
            std::mem::DropGuard::new(e.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 8));
    {
        let tc: Value<Templated_char_> = Rc::new(RefCell::new(<Templated_char_>::default()));
        let _dtor_tc =
            std::mem::DropGuard::new(tc.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        let ti: Value<Templated_int_> = Rc::new(RefCell::new(<Templated_int_>::default()));
        let _dtor_ti =
            std::mem::DropGuard::new(ti.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 13));
    {
        let a: Value<Copied> = Rc::new(RefCell::new(Copied { v: 5 }));
        let _dtor_a =
            std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        let b: Value<Copied> = Rc::new(RefCell::new((*a.borrow()).clone()));
        let _dtor_b =
            std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!(({ (*b.borrow()).v } == 5));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == 15));
    {
        let o: Value<Ordered> = Rc::new(RefCell::new(Ordered {
            first: Tagged { tag: 1 },
            dummy1: 0,
            second: Tagged { tag: 2 },
            dummy2: 0,
            third: Tagged { tag: 3 },
        }));
        let _dtor_o =
            std::mem::DropGuard::new(o.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((order_count_2.with(|rc| *rc.borrow()) == 3));
    assert!(
        (({
            let __idx0 = (0) as usize;
            order_1.with(|rc| rc.borrow()[__idx0])
        }) == 3)
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            order_1.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            order_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    let mut before: i32 = global_0.with(|rc| *rc.borrow());
    {
        let cs: Value<S> = Rc::new(RefCell::new(<S>::default()));
        let _dtor_cs =
            std::mem::DropGuard::new(cs.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((global_0.with(|rc| *rc.borrow()) == (before + 1)));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = global_0.with(|_| ());
    let _ = order_1.with(|_| ());
    let _ = order_count_2.with(|_| ());
}
