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
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, i32 , Pointer<S >)]
#[constructor(constructor_3, i32 , Pointer<Const<S >>)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    pub a_: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub self__: Ptr<S>,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: i32, other: Pointer<S>) {
        let mut other = other.as_pointer();
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
        if (this == other) {
            field!(this, self__).write(Ptr::<S>::null());
        } else {
            field!(this, self__).write((other).clone());
        }
    }
    pub fn constructor_3(this: Ptr<Self>, mut a: i32, other: Pointer<Const<S>>) {
        let mut other = other.as_pointer();
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
        if (this == other) {
            field!(this, self__).write(Ptr::<S>::null());
        }
    }
    pub fn returns_this_reference(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn returns_this_pointer(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn inc(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, a_).with_mut(|__v| __v.postfix_inc());
        return (this).clone();
    }
    pub fn set_from_this(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, a_).write((this.with(|__s| __s.a_) + 1));
    }
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.a_);
    }
    pub fn twice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ S::get(LvalueRef::bind(this.clone())) }) * 2);
    }
    pub fn link(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, self__).write((this).clone());
    }
    pub fn bump_me(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ bump_0((this).clone()) });
    }
    pub fn cref(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn is(this: LvalueRef<Const<Self>>, mut o: Ptr<S>) -> bool {
        let this = this.as_pointer();
        return (o == this);
    }
    pub fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.delete();
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let __rhs = {
            let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::constructor_1(__v.as_pointer(), 0);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        this.write(__rhs);
    }
    pub fn copy_if_different_const(this: LvalueRef<Self>, mut other: Ptr<S>) -> bool {
        let this = this.as_pointer();
        if (this == other) {
            return false;
        }
        field!(this, a_).write(other.with(|__s| __s.a_));
        field!(this, self__).write(other.with(|__s| __s.self__.clone()));
        return true;
    }
    pub fn copy_if_different(this: LvalueRef<Self>, mut other: Ptr<S>) -> bool {
        let this = this.as_pointer();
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
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    pub a_: i32,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, a_).write(a);
        {
            field!(this, a_).with_mut(|__v| *__v = *__v * 2)
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(1));
    let ref_: Ptr<S> = ({ S::returns_this_reference(LvalueRef::bind(s.as_pointer())) });
    field!(ref_, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 2));
    let mut ptr: Ptr<S> = ({ S::returns_this_pointer(LvalueRef::bind(s.as_pointer())) });
    field!(ptr, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 3));
    ({
        S::inc(LvalueRef::bind(
            ({
                S::inc(LvalueRef::bind(
                    ({ S::inc(LvalueRef::bind(s.as_pointer())) }),
                ))
            }),
        ))
    });
    assert!(({ (*s.borrow()).a_ } == 6));
    ({ S::set_from_this(LvalueRef::bind(s.as_pointer())) });
    assert!(({ (*s.borrow()).a_ } == 7));
    assert!((({ S::twice(LvalueRef::bind(s.as_pointer()),) }) == 14));
    ({ S::link(LvalueRef::bind(s.as_pointer())) });
    assert!(({ { (*s.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    field!({ (*s.borrow()).self__.clone() }, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 8));
    ({ S::bump_me(LvalueRef::bind(s.as_pointer())) });
    assert!(({ (*s.borrow()).a_ } == 9));
    object!(d, D::constructor_1(3));
    assert!(({ (*d.borrow()).a_ } == 6));
    let cr: Ptr<S> = ({ S::cref(LvalueRef::bind(s.as_pointer())) });
    assert!((cr.with(|__s| __s.a_) == 9));
    object!(t, S::constructor_1(0));
    assert!(({ S::is(LvalueRef::bind(s.as_pointer()), (s.as_pointer()),) }));
    assert!((!({ S::is(LvalueRef::bind(s.as_pointer()), (t.as_pointer()),) })));
    let mut p: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        S::constructor_1(__p.clone(), 1);
        __p
    };
    let mut q: Ptr<S> = ({ S::returns_this_pointer(LvalueRef::bind((p).clone())) });
    field!(q, a_).with_mut(|__v| __v.postfix_inc());
    assert!((p.with(|__s| __s.a_) == 2));
    p.delete();
    let mut h: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        S::constructor_1(__p.clone(), 5);
        __p
    };
    ({ S::destroy(LvalueRef::bind((h).clone())) });
    ({ S::reset(LvalueRef::bind(s.as_pointer())) });
    assert!(({ (*s.borrow()).a_ } == 0));
    assert!((({ (*s.borrow()).self__.clone() }).is_null()));
    assert!(
        ((({ S::copy_if_different(LvalueRef::bind(s.as_pointer()), (s.as_pointer()),) }) as i32)
            == (false as i32))
    );
    assert!(
        ((({ S::copy_if_different_const(LvalueRef::bind(s.as_pointer()), (s.as_pointer()),) })
            as i32)
            == (false as i32))
    );
    object!(other, S::constructor_1(22));
    assert!(
        ((({ S::copy_if_different(LvalueRef::bind(s.as_pointer()), (other.as_pointer()),) })
            as i32)
            == (true as i32))
    );
    assert!(({ (*s.borrow()).a_ } == { (*other.borrow()).a_ }));
    assert!(({ { (*s.borrow()).self__.clone() } } == { { (*other.borrow()).self__.clone() } }));
    object!(u, S::constructor_2(1, Pointer::bind((s.as_pointer()))));
    assert!(({ { (*u.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    object!(s_const, S::constructor_1(100));
    object!(
        u1,
        S::constructor_3(1, Pointer::bind((s_const.as_pointer())))
    );
    assert!((({ (*u1.borrow()).self__.clone() }).is_null()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
