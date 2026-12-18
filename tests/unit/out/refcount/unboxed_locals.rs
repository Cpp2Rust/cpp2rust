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
pub fn inc_1(r: LvalueRef<i32>) {
    let r = r.as_pointer();
    r.with_mut(|__v| {
        __v.prefix_inc();
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn total_2(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = v.as_pointer();
    let mut s: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin_const(((v).clone()).bind_lvalue_const())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end_const(((v).clone()).bind_lvalue_const())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            s += x;
        }
    }
    return s;
}
pub fn sum_3(mut arr: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(arr, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let mut steps: i32 = 0;
    'loop_: while (n > 0) {
        n -= step;
        steps.postfix_inc();
    }
    return steps;
}
pub trait Shape {
    fn scale(&mut self, factor: i32) -> i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, Copyable, Constructors)]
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
    let mut plain: i32 = 1;
    plain += 2;
    plain.postfix_inc();
    assert!((plain == 4));
    let mut typed: i32 = (plain + 1);
    assert!((typed == 5));
    let addr: Value<i32> = Rc::new(RefCell::new(0));
    ({ set_0((addr.as_pointer()), 5) });
    assert!(({ ((*addr.borrow()) == 5) }));
    let ref_: Value<i32> = Rc::new(RefCell::new(1));
    ({ inc_1(LvalueRef::bind(ref_.as_pointer())) });
    let alias: Ptr<i32> = ref_.as_pointer();
    alias.with_mut(|__v| __v.postfix_inc());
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
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    arr[(0) as usize] = (arr[(3) as usize] * 2);
    arr[(1) as usize].postfix_inc();
    assert!(((arr[(0) as usize] + arr[(1) as usize]) == 11));
    let elem: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    ({ set_0((elem.decay().offset(1)), 6) });
    assert!(({ ((*elem.borrow())[(1) as usize] == 6) }));
    let decayed: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    assert!((({ sum_3(decayed.decay(), 3,) }) == 6));
    let elem_ref: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 1])));
    ({ inc_1(LvalueRef::bind(elem_ref.decay().offset(0))) });
    assert!(({ ((*elem_ref.borrow())[(0) as usize] == 2) }));
    let mut p: Ptr<i32> = (addr.as_pointer());
    p = (elem.decay().offset(0));
    p.write(9);
    assert!(({ ((*elem.borrow())[(0) as usize] == 9) }));
    let mut str: [i8; 8] = b"abc\0\0\0\0\0".map(i8::from_byte);
    str[(0) as usize] = ('x' as i8);
    assert!(
        (((str[(0) as usize] as i32) == (('x' as i8) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as i8) as i32)))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!(((zeros[(0) as usize] == 0_f64) && (zeros[(15) as usize] == 1.5_f64)));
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
    assert!(((pair.second == 4) && (heap.with(|__s| __s.first) == 3)));
    heap.delete();
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::constructor(
        (vec_.clone()),
        (
            (3_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    let four: Value<i32> = Rc::new(RefCell::new(4));
    CxxVector::push_back(
        (vec_.as_pointer()).bind_lvalue(),
        (four.as_pointer()).bind_lvalue_const(),
    );
    let __rhs = (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize))
        .bind_lvalue())
    .as_pointer()
    .read())
        + 1);
    (CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(__rhs);
    (CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    assert!(
        (((CxxVector::size((vec_.as_pointer()).bind_lvalue_const()) == 4_usize)
            && (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 5))
            && (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 2))
    );
    let high: Value<i32> = Rc::new(RefCell::new(3));
    let mut low: i32 = {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(__tmp_1 = Rc::new(RefCell::new(2))),) {
            (__tmp_0,) => {
                if LessThanComparable::is_less(
                    ((__tmp_0).clone()).clone().bind_lvalue_const(),
                    (high.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_0).clone()).bind_lvalue_const()
                } else {
                    (high.as_pointer()).bind_lvalue_const()
                }
            }
        })
        .as_pointer()
        .read())
    };
    assert!((low == 2));
    object!(by_ref, (CxxVector<i32>), |by_ref| Constructor::constructor(
        (by_ref.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(3))).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!((({ total_2(LvalueRef::bind(by_ref.as_pointer()),) }) == 6));
    object!(elem_ptr, (CxxVector<i32>), |elem_ptr| {
        Constructor::constructor(
            (elem_ptr.clone()),
            (
                (2_usize),
                ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    ({
        set_0(
            ((CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()),
            7,
        )
    });
    assert!(
        (((CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    object!(data, (CxxVector<i32>), |data| Constructor::constructor(
        (data.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const()
        )
    ));
    ({ set_0(CxxVector::data((data.as_pointer()).bind_lvalue()), 8) });
    assert!(
        (((CxxVector::element((data.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 8)
    );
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
