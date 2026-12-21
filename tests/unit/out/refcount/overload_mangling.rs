#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn inc_0(mut p: Ptr<i32>) {
    {
        p.with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn add_1(mut p: Ptr<i32>, mut n: i32) {
    {
        p.with_mut(|__v| *__v = *__v + n)
    };
}
pub fn twice_2(mut n: i32) -> i32 {
    return (n * 2);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Access_S_ {}
impl Access_S_ {
    pub fn get_1(self: LvalueRef<Self>, mut p: Ptr<S>) -> i32 {
        let this = self.as_pointer();
        return p.with(|__s| __s.base);
    }
    pub fn get_2(self: LvalueRef<Self>, mut p: Ptr<S>) -> i32 {
        let this = self.as_pointer();
        return (p.with(|__s| __s.base) + 1);
    }
    pub fn ref_3(self: LvalueRef<Self>, r: LvalueRef<S>) -> i32 {
        let this = self.as_pointer();
        let r = r.as_pointer();
        return (r.with(|__s| __s.base) + 2);
    }
    pub fn ref_4(self: LvalueRef<Self>, r: LvalueRef<Const<S>>) -> i32 {
        let this = self.as_pointer();
        let r = r.as_pointer();
        return (r.with(|__s| __s.base) + 3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub base: i32,
}
impl S {
    pub fn plain_4(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + x);
    }
    pub fn plain_5(self: LvalueRef<Const<Self>>, mut x: i64) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.base) + (x as i32)) + 1);
    }
    pub fn take_6(self: LvalueRef<Const<Self>>, x: LvalueRef<i32>) -> i32 {
        let this = self.as_pointer();
        let x = x.as_pointer();
        return (({ this.with(|__s| __s.base) } + { (x.read()) }) + 1);
    }
    pub fn take_7(self: LvalueRef<Const<Self>>, x: RvalueRef<i32>) -> i32 {
        let this = self.as_pointer();
        let x = x.as_pointer();
        return (({ this.with(|__s| __s.base) } + { (x.read()) }) + 2);
    }
    pub fn pick_8(
        self: LvalueRef<Const<Self>>,
        p: ParameterObject<(Value<i32>, Value<i32>)>,
    ) -> i32 {
        let p = p.as_pointer();
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + (*(*p.upgrade().deref()).0.borrow()));
    }
    pub fn pick_9(
        self: LvalueRef<Const<Self>>,
        p: ParameterObject<(Value<i32>, Value<i64>)>,
    ) -> i32 {
        let p = p.as_pointer();
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + ((*(*p.upgrade().deref()).1.borrow()) as i32));
    }
    pub fn apply_10(self: LvalueRef<Const<Self>>, mut f: FnPtr<fn(Ptr<i32>)>, x: i32) -> i32 {
        let this = self.as_pointer();
        let x: Value<i32> = Rc::new(RefCell::new(x));
        ({ f.call((x.as_pointer())) });
        return (this.with(|__s| __s.base) + (*x.borrow()));
    }
    pub fn apply_11(self: LvalueRef<Const<Self>>, mut f: FnPtr<fn(Ptr<i32>, i32)>, x: i32) -> i32 {
        let this = self.as_pointer();
        let x: Value<i32> = Rc::new(RefCell::new(x));
        ({ f.call((x.as_pointer()), 10) });
        return (this.with(|__s| __s.base) + (*x.borrow()));
    }
    pub fn apply_12(self: LvalueRef<Const<Self>>, mut f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return ({ this.with(|__s| __s.base) } + { ({ f.call(x) }) });
    }
    pub fn combine_13(
        self: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(Value<i32>, Value<i64>)>>,
        mut f: FnPtr<fn(i32) -> i32>,
        mut q: Ptr<i32>,
        mut n: u64,
    ) -> i32 {
        let this = self.as_pointer();
        let p = p.as_pointer();
        return ({
            ({
                ({ this.with(|__s| __s.base) } + { ((*(*p.upgrade().deref()).1.borrow()) as i32) })
            } + { ({ f.call((q.read())) }) })
        } + { (n as i32) });
    }
    pub fn combine_14(
        self: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
        mut f: FnPtr<fn(Ptr<i32>, i32)>,
        mut q: Ptr<i32>,
        mut n: u64,
    ) -> i32 {
        let this = self.as_pointer();
        let p = p.as_pointer();
        ({ f.call((q).clone(), (n as i32)) });
        return ({ ({ this.with(|__s| __s.base) } + { (*(*p.upgrade().deref()).0.borrow()) }) }
            + { (q.read()) });
    }
    pub fn width_1_char(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + (x * (::std::mem::size_of::<i8>() as i32)));
    }
    pub fn width_1_int(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + (x * (::std::mem::size_of::<i32>() as i32)));
    }
    pub fn scale_2_2(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + (x * 2));
    }
    pub fn scale_2_3(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.base) + (x * 3));
    }
    pub fn count_3(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.base) + x) + (0 as i32));
    }
    pub fn count_3_int_long(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.base) + x) + (2 as i32));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Box_ {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { base: 100 }));
    assert!((({ s.as_pointer().bind_lvalue_const().width_1_char(3,) }) == 103));
    assert!((({ s.as_pointer().bind_lvalue_const().width_1_int(3,) }) == 112));
    assert!((({ s.as_pointer().bind_lvalue_const().scale_2_2(5,) }) == 110));
    assert!((({ s.as_pointer().bind_lvalue_const().scale_2_3(5,) }) == 115));
    assert!((({ s.as_pointer().bind_lvalue_const().count_3(1,) }) == 101));
    assert!((({ s.as_pointer().bind_lvalue_const().count_3_int_long(1,) }) == 103));
    assert!((({ s.as_pointer().bind_lvalue_const().plain_4(1,) }) == 101));
    assert!((({ s.as_pointer().bind_lvalue_const().plain_5(1_i64,) }) == 102));
    let y: Value<i32> = Rc::new(RefCell::new(1));
    assert!(
        (({
            s.as_pointer()
                .bind_lvalue_const()
                .take_6(LvalueRef::bind(y.as_pointer()))
        }) == 102)
    );
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
                s.as_pointer()
                    .bind_lvalue_const()
                    .take_7(RvalueRef::bind(__tmp_0.as_pointer()))
            }) == 107)
        )
    };
    {
        temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((1))),
                        Rc::new(RefCell::new((2)))
                    )))
                );
                s.as_pointer()
                    .bind_lvalue_const()
                    .pick_8(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 101)
        )
    };
    {
        temporary!(__tmp_2: Value<(Value<i32>, Value<i64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((1))),
                        Rc::new(RefCell::new((2_i64)))
                    )))
                );
                s.as_pointer()
                    .bind_lvalue_const()
                    .pick_9(ParameterObject::bind(__tmp_2.as_pointer()))
            }) == 102)
        )
    };
    assert!(
        (({
            s.as_pointer()
                .bind_lvalue_const()
                .apply_10(FnPtr::<fn(Ptr<i32>)>::new(inc_0), 1)
        }) == 102)
    );
    assert!(
        (({
            s.as_pointer()
                .bind_lvalue_const()
                .apply_11(FnPtr::<fn(Ptr<i32>, i32)>::new(add_1), 1)
        }) == 111)
    );
    assert!(
        (({
            s.as_pointer()
                .bind_lvalue_const()
                .apply_12(FnPtr::<fn(i32) -> i32>::new(twice_2), 3)
        }) == 106)
    );
    let c: Value<i32> = Rc::new(RefCell::new(3));
    {
        temporary!(__tmp_3: Value<(Value<i32>, Value<i64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((1))),
                        Rc::new(RefCell::new((2_i64)))
                    )))
                );
                s.as_pointer().bind_lvalue_const().combine_13(
                    LvalueRef::bind(__tmp_3.as_pointer()),
                    FnPtr::<fn(i32) -> i32>::new(twice_2),
                    (c.as_pointer()),
                    4_u64,
                )
            }) == 112)
        )
    };
    let z: Value<i32> = Rc::new(RefCell::new(1));
    {
        temporary!(__tmp_4: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((1))),
                        Rc::new(RefCell::new((2)))
                    )))
                );
                s.as_pointer().bind_lvalue_const().combine_14(
                    LvalueRef::bind(__tmp_4.as_pointer()),
                    FnPtr::<fn(Ptr<i32>, i32)>::new(add_1),
                    (z.as_pointer()),
                    5_u64,
                )
            }) == 107)
        )
    };
    assert!(({ ((*z.borrow()) == 6) }));
    let a: Value<Access_S_> = Rc::new(RefCell::new(<Access_S_>::default()));
    let mut cs: Ptr<S> = (s.as_pointer());
    let cr: Ptr<S> = s.as_pointer();
    assert!((({ a.as_pointer().bind_lvalue().get_1((s.as_pointer()),) }) == 100));
    assert!((({ a.as_pointer().bind_lvalue().get_2((cs).clone(),) }) == 101));
    assert!(
        (({
            a.as_pointer()
                .bind_lvalue()
                .ref_3(LvalueRef::bind(s.as_pointer()))
        }) == 102)
    );
    assert!(
        (({
            a.as_pointer()
                .bind_lvalue()
                .ref_4(LvalueRef::bind((cr).clone()))
        }) == 103)
    );
    let mut b: Box_ = Box_ { v: 4 };
    assert!((b.v == 4));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
