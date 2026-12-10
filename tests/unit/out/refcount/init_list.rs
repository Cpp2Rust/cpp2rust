extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(list: ParameterObject<CxxInitializerList<i32>>) {
    let list = list.as_pointer();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Pair,
}
impl Holder {
    pub fn operator_assign_1(this: Ptr<Self>, o: Ptr<Pair>) -> Ptr<Holder> {
        field!(this, p).write({ (*o.upgrade().deref()) });
        return (this).clone();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, p).write(Pair { a: 0, b: 0 });
    }
}
pub fn sum_1(p: Ptr<Pair>) -> i32 {
    return ({ p.with(|__s| __s.a) } + { p.with(|__s| __s.b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Seven {
    #[offset(0)]
    pub v: i32,
}
impl Seven {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Seven {
    fn default() -> Self {
        { Seven { v: 7 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut i1: i32 = 3;
    let mut i2: i32 = 0_i32;
    let mut carr1: [i32; 2] = [1, 2];
    let mut carr2: [i32; 3] = [1, 0_i32, 0_i32];
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([1, 2, 3])));
    object!(vec_, CxxVector<i32>, |vec_| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (vec_.clone()),
            ((temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,])))).decay(),
                    3
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_3: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([1, 2, 3, 4,])))).decay(),
                    4
                )))
            );
            f_0(ParameterObject::bind(__tmp_2.as_pointer()))
        })
    };
    let p: Value<Pair> = Rc::new(RefCell::new(Pair { a: 1, b: 2 }));
    object!(h, Holder::constructor_1());
    Holder::operator_assign_1(h.as_pointer(), p.as_pointer());
    assert!(({ (*h.borrow()).p.a } == 1) && ({ (*h.borrow()).p.b } == 2));
    assert!((({ sum_1(p.as_pointer(),) }) == 3));
    let mut sevens: [Seven; 4] = [Seven { v: 7 }; 4];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                assert!((sevens[(i) as usize].v == 7));
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
