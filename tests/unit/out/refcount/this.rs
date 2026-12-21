#![feature(arbitrary_self_types)]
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    pub a_: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub self__: Ptr<S>,
}
impl S {
    pub fn constructor_1(self: Ptr<Self>, mut a: i32) {
        field!(self, a_).write(a);
        field!(self, self__).write(Ptr::<S>::null());
    }
    pub fn constructor_2(self: Ptr<Self>, mut a: i32, mut other: Ptr<S>) {
        field!(self, a_).write(a);
        field!(self, self__).write(Ptr::<S>::null());
        if (self == other) {
            field!(self, self__).write(Ptr::<S>::null());
        } else {
            field!(self, self__).write((other).clone());
        }
    }
    pub fn constructor_3(self: Ptr<Self>, mut a: i32, mut other: Ptr<S>) {
        field!(self, a_).write(a);
        field!(self, self__).write(Ptr::<S>::null());
        if (self == other) {
            field!(self, self__).write(Ptr::<S>::null());
        }
    }
    pub fn returns_this_reference(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = self.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn returns_this_pointer(self: LvalueRef<Self>) -> Ptr<S> {
        let this = self.as_pointer();
        return (this).clone();
    }
    pub fn inc(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = self.as_pointer();
        field!(this, a_).with_mut(|__v| __v.postfix_inc());
        return LvalueRef::bind((this).clone());
    }
    pub fn set_from_this(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        field!(this, a_).write((this.with(|__s| __s.a_) + 1));
    }
    pub fn get(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.a_);
    }
    pub fn twice(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return (({ this.clone().bind_lvalue().get() }) * 2);
    }
    pub fn link(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        field!(this, self__).write((this).clone());
    }
    pub fn bump_me(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        ({ bump_0((this).clone()) });
    }
    pub fn cref(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let this = self.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn is(self: LvalueRef<Const<Self>>, mut o: Ptr<S>) -> bool {
        let this = self.as_pointer();
        return (o == this);
    }
    pub fn destroy_(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        this.delete();
    }
    pub fn reset(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        let __rhs = {
            let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::constructor_1(__v.as_pointer(), 0);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        this.write(__rhs);
    }
    pub fn copy_if_different_const(self: LvalueRef<Self>, mut other: Ptr<S>) -> bool {
        let this = self.as_pointer();
        if (this == other) {
            return false;
        }
        field!(this, a_).write(other.with(|__s| __s.a_));
        field!(this, self__).write(other.with(|__s| __s.self__.clone()));
        return true;
    }
    pub fn copy_if_different(self: LvalueRef<Self>, mut other: Ptr<S>) -> bool {
        let this = self.as_pointer();
        if (this == other) {
            return false;
        }
        field!(this, a_).write(other.with(|__s| __s.a_));
        field!(this, self__).write(other.with(|__s| __s.self__.clone()));
        return true;
    }
}
pub fn bump_0(mut p: Ptr<S>) {
    field!(p, a_).with_mut(|__v| __v.postfix_inc());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    pub a_: i32,
}
impl D {
    pub fn constructor_1(self: Ptr<Self>, mut a: i32) {
        field!(self, a_).write(a);
        {
            field!(self, a_).with_mut(|__v| *__v = *__v * 2)
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(1));
    let ref_: Ptr<S> = ({ s.as_pointer().bind_lvalue().returns_this_reference() }).as_pointer();
    field!(ref_, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 2));
    let mut ptr: Ptr<S> = ({ s.as_pointer().bind_lvalue().returns_this_pointer() });
    field!(ptr, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 3));
    ({
        ({
            ({ s.as_pointer().bind_lvalue().inc() })
                .as_pointer()
                .bind_lvalue()
                .inc()
        })
        .as_pointer()
        .bind_lvalue()
        .inc()
    });
    assert!(({ (*s.borrow()).a_ } == 6));
    ({ s.as_pointer().bind_lvalue().set_from_this() });
    assert!(({ (*s.borrow()).a_ } == 7));
    assert!((({ s.as_pointer().bind_lvalue().twice() }) == 14));
    ({ s.as_pointer().bind_lvalue().link() });
    assert!(({ { (*s.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    field!({ (*s.borrow()).self__.clone() }, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 8));
    ({ s.as_pointer().bind_lvalue().bump_me() });
    assert!(({ (*s.borrow()).a_ } == 9));
    object!(d, D::constructor_1(3));
    assert!(({ (*d.borrow()).a_ } == 6));
    let cr: Ptr<S> = ({ s.as_pointer().bind_lvalue_const().cref() }).as_pointer();
    assert!((cr.with(|__s| __s.a_) == 9));
    object!(t, S::constructor_1(0));
    assert!(({ s.as_pointer().bind_lvalue_const().is((s.as_pointer()),) }));
    assert!((!({ s.as_pointer().bind_lvalue_const().is((t.as_pointer()),) })));
    let mut p: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        S::constructor_1(__p.clone(), 1);
        __p
    };
    let mut q: Ptr<S> = ({ (p).clone().bind_lvalue().returns_this_pointer() });
    field!(q, a_).with_mut(|__v| __v.postfix_inc());
    assert!((p.with(|__s| __s.a_) == 2));
    p.delete();
    let mut h: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        S::constructor_1(__p.clone(), 5);
        __p
    };
    ({ (h).clone().bind_lvalue().destroy_() });
    ({ s.as_pointer().bind_lvalue().reset() });
    assert!(({ (*s.borrow()).a_ } == 0));
    assert!((({ (*s.borrow()).self__.clone() }).is_null()));
    assert!(
        ((({
            s.as_pointer()
                .bind_lvalue()
                .copy_if_different((s.as_pointer()))
        }) as i32)
            == (false as i32))
    );
    assert!(
        ((({
            s.as_pointer()
                .bind_lvalue()
                .copy_if_different_const((s.as_pointer()))
        }) as i32)
            == (false as i32))
    );
    object!(other, S::constructor_1(22));
    assert!(
        ((({
            s.as_pointer()
                .bind_lvalue()
                .copy_if_different((other.as_pointer()))
        }) as i32)
            == (true as i32))
    );
    assert!(({ (*s.borrow()).a_ } == { (*other.borrow()).a_ }));
    assert!(({ { (*s.borrow()).self__.clone() } } == { { (*other.borrow()).self__.clone() } }));
    object!(u, S::constructor_2(1, (s.as_pointer())));
    assert!(({ { (*u.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    object!(s_const, S::constructor_1(100));
    object!(u1, S::constructor_3(1, (s_const.as_pointer())));
    assert!((({ (*u1.borrow()).self__.clone() }).is_null()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
