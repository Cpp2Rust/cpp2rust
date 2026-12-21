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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct MyContainer_int_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<i32>,
}
impl MyContainer_int_ {
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (CxxVector::back((field_ptr!(this, vec_)).bind_lvalue())).as_pointer(),
        );
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let item = item.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MyContainer_int_>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0, vec_)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, vec_)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct MyContainer_char_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<i8>,
}
impl MyContainer_char_ {
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: LvalueRef<Self>) -> LvalueRef<i8> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (CxxVector::back((field_ptr!(this, vec_)).bind_lvalue())).as_pointer(),
        );
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<i8>>) {
        let this = this.as_pointer();
        let item = item.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MyContainer_char_>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0, vec_)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, vec_)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct MyContainer_float_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<f32>,
}
impl MyContainer_float_ {
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: LvalueRef<Self>) -> LvalueRef<f32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (CxxVector::back((field_ptr!(this, vec_)).bind_lvalue())).as_pointer(),
        );
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<f32>>) {
        let this = this.as_pointer();
        let item = item.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MyContainer_float_>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0, vec_)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, vec_)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct Boxed_short_ {
    #[offset(0)]
    pub value: i16,
}
impl Boxed_short_ {
    pub fn twice(mut v: i16) -> i16 {
        return (((v as i32) + (v as i32)) as i16);
    }
    pub fn plus(this: LvalueRef<Const<Self>>, mut other: i16) -> i16 {
        let this = this.as_pointer();
        return (((this.with(|__s| __s.value) as i32) + (other as i32)) as i16);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub value: i32,
}
impl Boxed_int_ {
    pub fn twice(mut v: i32) -> i32 {
        return (v + v);
    }
    pub fn plus(this: LvalueRef<Const<Self>>, mut other: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.value) + other);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Boxed_long_ {
    #[offset(0)]
    pub value: i64,
}
impl Boxed_long_ {
    pub fn twice(mut v: i64) -> i64 {
        return (v + v);
    }
    pub fn plus(this: LvalueRef<Const<Self>>, mut other: i64) -> i64 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.value) + other);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_int__Inner_int_ {
    #[offset(0)]
    pub t: i32,
    #[offset(4)]
    pub u: i32,
}
impl Outer_int__Inner_int_ {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Outer_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Outer_int_ {
    pub fn with(this: LvalueRef<Const<Self>>, mut n: i32) -> Outer_int__Inner_int_ {
        let this = this.as_pointer();
        return Outer_int__Inner_int_ {
            t: this.with(|__s| __s.v),
            u: n,
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Outer_long__Inner_int_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i32,
}
impl Outer_long__Inner_int_ {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Outer_long__Inner_char_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i8,
}
impl Outer_long__Inner_char_ {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_long_ {
    #[offset(0)]
    pub v: i64,
}
impl Outer_long_ {
    pub fn with(this: LvalueRef<Const<Self>>, mut n: i32) -> Outer_long__Inner_int_ {
        let this = this.as_pointer();
        return Outer_long__Inner_int_ {
            t: this.with(|__s| __s.v),
            u: n,
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub i: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(ev, (CxxVector<Elem>), |ev| Constructor::construct(
        (ev.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (ev.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Elem { i: 2 }))).as_pointer()).bind_rvalue(),
    );
    assert!(
        ((CxxVector::element((ev.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.i)
            == 2)
    );
    assert!(((({ Boxed_short_::twice(2_i16,) }) as i32) == 4));
    let oi: Value<Outer_int_> = Rc::new(RefCell::new(Outer_int_ { v: 3 }));
    {
        temporary!(__tmp_0: Value<Outer_int__Inner_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                Outer_int__Inner_int_::sum(LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        ({ Outer_int_::with(LvalueRef::bind(oi.as_pointer()), 4,) })
                    ))
                )))
            }) == 7)
        )
    };
    let ol: Value<Outer_long_> = Rc::new(RefCell::new(Outer_long_ { v: 5_i64 }));
    let ic: Value<Outer_long__Inner_char_> = Rc::new(RefCell::new(Outer_long__Inner_char_ {
        t: 6_i64,
        u: ('a' as i8),
    }));
    {
        temporary!(__tmp_1: Value<Outer_long__Inner_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                Outer_long__Inner_int_::sum(LvalueRef::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        ({ Outer_long_::with(LvalueRef::bind(ol.as_pointer()), 2,) })
                    ))
                )))
            }) == 7)
        )
    };
    assert!(
        (({ Outer_long__Inner_char_::sum(LvalueRef::bind(ic.as_pointer()),) })
            == (6 + (('a' as i8) as i32)))
    );
    assert!((({ Boxed_int_::twice(3,) }) == 6));
    let bi: Value<Boxed_int_> = Rc::new(RefCell::new(Boxed_int_ { value: 4 }));
    assert!((({ Boxed_int_::plus(LvalueRef::bind(bi.as_pointer()), 5,) }) == 9));
    assert!((({ Boxed_long_::twice(10_i64,) }) == 20_i64));
    let bl: Value<Boxed_long_> = Rc::new(RefCell::new(Boxed_long_ { value: 7_i64 }));
    assert!((({ Boxed_long_::plus(LvalueRef::bind(bl.as_pointer()), 1_i64,) }) == 8_i64));
    object!(imc, MyContainer_int_::constructor_1());
    assert!(({ MyContainer_int_::empty(LvalueRef::bind(imc.as_pointer()),) }));
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(1)));
            MyContainer_int_::push_back(
                LvalueRef::bind(imc.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        })
    };
    assert!(
        ((({ MyContainer_int_::size(LvalueRef::bind(imc.as_pointer()),) }) == 1_usize)
            && ((({ MyContainer_int_::back_4(LvalueRef::bind(imc.as_pointer()),) }).read()) == 1))
    );
    ({ MyContainer_int_::pop_back(LvalueRef::bind(imc.as_pointer())) });
    assert!(({ MyContainer_int_::empty(LvalueRef::bind(imc.as_pointer()),) }));
    object!(cmc, MyContainer_char_::constructor_1());
    assert!(({ MyContainer_char_::empty(LvalueRef::bind(cmc.as_pointer()),) }));
    {
        temporary!(__tmp_3: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(('a' as i8))));
            MyContainer_char_::push_back(
                LvalueRef::bind(cmc.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
    assert!(
        ((({ MyContainer_char_::size(LvalueRef::bind(cmc.as_pointer()),) }) == 1_usize)
            && (((({ MyContainer_char_::back_4(LvalueRef::bind(cmc.as_pointer()),) }).read())
                as i32)
                == (('a' as i8) as i32)))
    );
    ({ MyContainer_char_::pop_back(LvalueRef::bind(cmc.as_pointer())) });
    assert!(({ MyContainer_char_::empty(LvalueRef::bind(cmc.as_pointer()),) }));
    object!(fmc, MyContainer_float_::constructor_1());
    assert!(({ MyContainer_float_::empty(LvalueRef::bind(fmc.as_pointer()),) }));
    {
        temporary!(__tmp_4: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new((1_f64 as f32))));
            MyContainer_float_::push_back(
                LvalueRef::bind(fmc.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    assert!(
        ((({ MyContainer_float_::size(LvalueRef::bind(fmc.as_pointer()),) }) == 1_usize)
            && (((({ MyContainer_float_::back_4(LvalueRef::bind(fmc.as_pointer()),) }).read())
                as f64)
                == 1_f64))
    );
    ({ MyContainer_float_::pop_back(LvalueRef::bind(fmc.as_pointer())) });
    assert!(({ MyContainer_float_::empty(LvalueRef::bind(fmc.as_pointer()),) }));
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
