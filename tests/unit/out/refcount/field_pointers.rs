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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Inner {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Header {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    pub size: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(104)]
pub struct Outer {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    #[byte_size(12)]
    pub inner: Inner,
    #[offset(16)]
    #[byte_size(36)]
    #[array_len(3)]
    pub items: Box<[Inner]>,
    #[offset(56)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(80)]
    #[byte_size(8)]
    pub cursor: Ptr<i32>,
    #[offset(88)]
    #[byte_size(16)]
    #[array_len(4)]
    pub buf: Box<[i32]>,
}
impl Outer {
    pub fn next(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return (array_elem!(this, buf, field!(this, x).with_mut(|__v| __v.postfix_inc())).read());
    }
    pub fn sum(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.x) + this.with(|__s| __s.inner.a));
    }
    pub fn push(self: LvalueRef<Self>, mut k: i32) {
        let this = self.as_pointer();
        CxxVector::push_back_rvalue(
            (field_ptr!(this, v)).bind_lvalue(),
            ((Rc::new(RefCell::new((k + this.with(|__s| __s.x))))).as_pointer()).bind_rvalue(),
        );
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        field!(self, x).write({ (*_a0.upgrade().deref()).x });
        field!(self, inner).write({ (*_a0.upgrade().deref()).inner.clone() });
        field!(self, items).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| ((*_a0.upgrade().deref()).items[(__i) as usize]).clone(),
        )));
        Constructor::construct((field_ptr!(self, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(self, cursor).write({ (*_a0.upgrade().deref()).cursor.clone() });
        field!(self, buf).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).buf[(__i) as usize],
        )));
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, x).write(0_i32);
        field!(self, inner).write(<Inner>::default());
        field!(self, items).write((0..3).map(|_| <Inner>::default()).collect::<Box<[Inner]>>());
        Constructor::construct((field_ptr!(self, v)), ());
        field!(self, cursor).write(Ptr::<i32>::null());
        field!(self, buf).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
}
pub fn set_0(mut p: Ptr<i32>, mut value: i32) {
    p.write(value);
}
pub fn bump_1(mut o: Ptr<Outer>) -> i32 {
    field!(o, x).with_mut(|__v| __v.postfix_inc());
    return 1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, (Outer), |o| {
        (field_ptr!(o.clone(), x)).write(0_i32);
        (field_ptr!(o.clone(), inner)).write(<Inner>::default());
        (field_ptr!(o.clone(), items)).write(Box::<[_]>::from([
            <Inner>::default(),
            <Inner>::default(),
            <Inner>::default(),
        ]));
        Constructor::construct((field_ptr!(o.clone(), v)), ());
        (field_ptr!(o.clone(), cursor)).write(Ptr::<i32>::null());
        (field_ptr!(o.clone(), buf)).write(Box::<[_]>::from([0; 4]));
    });
    (*o.borrow_mut()).x = 1;
    let mut px: Ptr<i32> = (field_ptr!(o.as_pointer(), x));
    px.write(2);
    assert!(({ (*o.borrow()).x } == 2));
    let mut pa: Ptr<i32> = (field_ptr!(field_ptr!(o.as_pointer(), inner), a));
    ({ set_0((pa).clone(), 3) });
    assert!(({ (*o.borrow()).inner.a } == 3));
    let mut pi: Ptr<i32> = (field_ptr!(
        array_field_ptr!(o.as_pointer(), items).offset((1) as isize),
        a
    ));
    pi.write(4);
    assert!((array_elem!(o.as_pointer(), items, 1).with(|__s| __s.a) == 4));
    assert!(
        ({
            (field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((0) as isize),
                a
            ))
        } != { (pi).clone() })
    );
    let mut name: Ptr<i8> = array_field_ptr!(field_ptr!(o.as_pointer(), inner), name);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                elem!(name, i).write((((('a' as i8) as i32) + i) as i8));
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((array_field_ptr!(field_ptr!(o.as_pointer(), inner), name))
            .to_c_string_iterator()
            .count()
            == 3_usize)
    );
    assert!(
        ({ name.offset((3) as isize) } == {
            (array_field_ptr!(field_ptr!(o.as_pointer(), inner), name).offset((3) as isize))
        })
    );
    (*o.borrow_mut()).cursor = (array_field_ptr!(o.as_pointer(), buf).offset((1) as isize));
    { (*o.borrow()).cursor.clone() }.write(5);
    {
        { (*o.borrow_mut()).cursor.postfix_inc() }.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((array_elem!(o.as_pointer(), buf, 1).read()) == 6)
            && ({ { (*o.borrow()).cursor.clone() } } == {
                (array_field_ptr!(o.as_pointer(), buf).offset((2) as isize))
            }))
    );
    (*o.borrow_mut()).x = 0;
    let mut first: i32 = ({ o.as_pointer().bind_lvalue().next() });
    assert!(((first == 0) && ({ (*o.borrow()).x } == 1)));
    let __rhs = ({ (*o.borrow()).inner.a } + ({ bump_1((o.as_pointer())) }));
    (*o.borrow_mut()).x = __rhs;
    assert!(({ (*o.borrow()).x } == 4));
    ({ o.as_pointer().bind_lvalue().push({ (*o.borrow()).inner.a }) });
    assert!(
        ((CxxVector::size((field_ptr!(o.as_pointer(), v)).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((field_ptr!(o.as_pointer(), v)).bind_lvalue(), (0_usize))
                .read())
                == 7))
    );
    assert!((({ o.as_pointer().bind_lvalue_const().sum() }) == 7));
    let y: Value<i32> = Rc::new(RefCell::new(0));
    {
        let mut __tmp_0 = {
            (field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((2) as isize),
                a
            ))
            .to_any()
        };
        (__tmp_0).memcpy(
            &((field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((1) as isize),
                a
            ))
            .to_any()),
            (::std::mem::size_of::<i32>()),
        );
        ((__tmp_0).clone())
    };
    {
        let mut __tmp_1 = { (y.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((2) as isize),
                a
            ))
            .to_any()),
            (::std::mem::size_of::<i32>()),
        );
        ((__tmp_1).clone())
    };
    assert!(({ ((*y.borrow()) == 4) }));
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 8])));
    let mut view: Ptr<Header> = bytes.decay().reinterpret_cast::<Header>();
    field!(view, tag).write(16909060);
    assert!(
        ({
            (((*bytes.borrow())[(0) as usize] as i32) == 4)
                || (((*bytes.borrow())[(3) as usize] as i32) == 4)
        })
    );
    ({ set_0((field_ptr!(view, tag)), 0) });
    assert!(
        ({
            (((*bytes.borrow())[(0) as usize] as i32) == 0)
                && (((*bytes.borrow())[(3) as usize] as i32) == 0)
        })
    );
    field!(view, size).write(1_i16);
    assert!(
        ({
            ((((*bytes.borrow())[(4) as usize] as i32) + ((*bytes.borrow())[(5) as usize] as i32))
                == 1)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
