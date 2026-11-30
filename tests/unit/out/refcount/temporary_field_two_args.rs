extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    CopyAssignable,
    Swappable,
    Default,
)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
}
impl MoveConstructible for Inner {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Inner>) {
        field!((*this), values).write(field!(_a0, values).with_mut(std::mem::take));
    }
}
impl MoveAssignable for Inner {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Inner>) -> Ptr<Inner> {
        field!((*this), values).with_mut(|__b0| {
            (*__b0) = field!(_a0, values).with_mut(std::mem::take);
        });
        return (*this).clone();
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
    CopyConstructible,
    CopyAssignable,
    Swappable,
    Default,
)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
}
impl MoveConstructible for Outer {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Outer>) {
        field!((*this), values).write(field!(_a0, values).with_mut(std::mem::take));
        field!((*this), inner).write({
            let __v: Value<Inner> = Rc::new(RefCell::new(<Inner>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { field_ptr!(_a0, inner) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
}
impl MoveAssignable for Outer {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Outer>) -> Ptr<Outer> {
        field!((*this), values).with_mut(|__b0| {
            (*__b0) = field!(_a0, values).with_mut(std::mem::take);
        });
        ({ MoveAssignable::move_assign(&field_ptr!((*this), inner), field_ptr!(_a0, inner)) });
        return (*this).clone();
    }
}
pub fn make_0() -> Outer {
    return Outer {
        values: Vec::from([1, 2, 3]),
        inner: Inner {
            values: Vec::from([4, 5, 6]),
        },
    };
}
pub fn two_1(a: Ptr<Vec<i32>>, b: Ptr<Vec<i32>>) -> i32 {
    return ({ (index!(a, 0_usize).read()) } + { (index!(b, 2_usize).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d\n",
        ({
            two_1(
                (match Rc::new(RefCell::new(({ make_0() }))).as_pointer() {
                    __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
                }),
                (match Rc::new(RefCell::new(({ make_0() }))).as_pointer() {
                    __tmp_1 => field_ref!(field_ptr!(__tmp_1, inner), values).as_pointer(),
                }),
            )
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
