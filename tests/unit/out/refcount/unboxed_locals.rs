extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(mut p: Ptr<i32>, mut v: i32) {
    p.write(v);
}
pub fn inc_1(r: Ptr<i32>) {
    PrefixIncrement::prefix_increment(((r).clone()).bind_lvalue());
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn total_2(v: Ptr<CxxVector<i32>>) -> i32 {
    let mut s: i32 = 0;
    'loop_: for x in Iterator::new(
        CxxVector::begin_const(((v).clone()).bind_lvalue_const()),
        CxxVector::end_const(((v).clone()).bind_lvalue_const()),
    ) {
        let mut x: i32 = (Indirection::indirection(((x).clone()).bind_lvalue_const())
            .as_pointer()
            .read());
        s += x;
    }
    return s;
}
pub fn sum_3(mut arr: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < n) {
            'for_body: {
                s += (elem!(arr, (*i.borrow())).read());
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return s;
}
pub fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let steps: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: while (n > 0) {
        n -= step;
        PrefixIncrement::prefix_increment((steps.as_pointer()).bind_lvalue());
    }
    return (*steps.borrow());
}
pub trait Shape {
    fn scale(&mut self, factor: i32) -> i32;
}
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, Copyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub side: i32,
}
impl Square {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, side).write(2);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let plain: Value<i32> = Rc::new(RefCell::new(1));
    (*plain.borrow_mut()) += 2;
    PrefixIncrement::prefix_increment((plain.as_pointer()).bind_lvalue());
    assert!(({ ((*plain.borrow()) == 4) }));
    let mut typed: i32 = ((*plain.borrow()) + 1);
    assert!((typed == 5));
    let addr: Value<i32> = Rc::new(RefCell::new(0));
    ({ set_0((addr.as_pointer()), 5) });
    assert!(({ ((*addr.borrow()) == 5) }));
    let ref_: Value<i32> = Rc::new(RefCell::new(1));
    ({ inc_1(ref_.as_pointer()) });
    let alias: Ptr<i32> = ref_.as_pointer();
    PrefixIncrement::prefix_increment(((alias).clone()).bind_lvalue());
    assert!(({ ((*ref_.borrow()) == 3) }));
    let captured: Value<i32> = Rc::new(RefCell::new(7));
    let get: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: Ptr<i32> = captured.as_pointer();
        },
        || -> i32 {
            return (captured.read());
        }
    )));
    (*captured.borrow_mut()) = 8;
    assert!(({ (({ (*get.borrow()).call() }) == 8) }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3, 4])));
    (*arr.borrow_mut())[(0) as usize] = { ((*arr.borrow())[(3) as usize] * 2) };
    PrefixIncrement::prefix_increment((arr.decay().offset(1)).bind_lvalue());
    assert!(({ (((*arr.borrow())[(0) as usize] + (*arr.borrow())[(1) as usize]) == 11) }));
    let elem: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 0])));
    ({ set_0((elem.decay().offset(1)), 6) });
    assert!(({ ((*elem.borrow())[(1) as usize] == 6) }));
    let decayed: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    assert!((({ sum_3(decayed.decay(), 3,) }) == 6));
    let elem_ref: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 1])));
    ({ inc_1(elem_ref.decay().offset(0)) });
    assert!(({ ((*elem_ref.borrow())[(0) as usize] == 2) }));
    let mut p: Ptr<i32> = (addr.as_pointer());
    p = (elem.decay().offset(0));
    p.write(9);
    assert!(({ ((*elem.borrow())[(0) as usize] == 9) }));
    let mut str: [i8; 8] = b"abc\0\0\0\0\0".map(i8::from_byte);
    str[(0) as usize] = ('x' as i8);
    assert!(
        ((str[(0) as usize] as i32) == (('x' as i8) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as i8) as i32))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!((zeros[(0) as usize] == 0_f64) && (zeros[(15) as usize] == 1.5_f64));
    assert!((({ countdown_4(10, 1,) }) == 10));
    assert!((({ countdown_4(10, 3,) }) == 4));
    let mut init: i32 = 3;
    let mut pair: Pair = Pair {
        first: init,
        second: (init + 1),
    };
    let mut heap: Ptr<Pair> = Ptr::alloc(Pair {
        first: init,
        second: init,
    });
    assert!((pair.second == 4) && (heap.with(|__s| __s.first) == 3));
    heap.delete();
    let vec_: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    3_usize,
                    (Rc::new(RefCell::new(1)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    let four: Value<i32> = Rc::new(RefCell::new(4));
    CxxVector::push_back(
        (vec_.as_pointer()).bind_lvalue(),
        (four.as_pointer()).bind_lvalue_const(),
    );
    let __rhs = ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), 3_usize).read()) + 1);
    CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).write(__rhs);
    PrefixIncrement::prefix_increment(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
    assert!(
        ((CxxVector::size((vec_.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).read()) == 5))
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize).read()) == 2)
    );
    let high: Value<i32> = Rc::new(RefCell::new(3));
    let mut low: i32 = {
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(2));
        (if LessThanComparable::is_less(
            __tmp_0.as_pointer().clone().bind_lvalue_const(),
            high.as_pointer().clone().bind_lvalue_const(),
        ) {
            __tmp_0.as_pointer()
        } else {
            high.as_pointer()
        }
        .read())
    };
    assert!((low == 2));
    let by_ref: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(3)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    assert!((({ total_2(by_ref.as_pointer(),) }) == 6));
    let elem_ptr: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(0)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    ({
        set_0(
            (CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), 1_usize)),
            7,
        )
    });
    assert!(((CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), 1_usize).read()) == 7));
    let data: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(0)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    ({ set_0(CxxVector::data((data.as_pointer()).bind_lvalue()), 8) });
    assert!(((CxxVector::element((data.as_pointer()).bind_lvalue(), 0_usize).read()) == 8));
    object!(square, Square::constructor_1());
    let mut shape: PtrDyn<dyn Shape> = (square.as_pointer()).to_dyn::<dyn Shape>(|w| w);
    assert!((({ (*shape.upgrade().deref_mut()).scale(3,) }) == 6));
    return 0;
}
impl Shape for Square {
    fn scale(&mut self, mut factor: i32) -> i32 {
        return (factor * { self.side });
    }
}
pub fn __cpp2rust_init_globals() {}
