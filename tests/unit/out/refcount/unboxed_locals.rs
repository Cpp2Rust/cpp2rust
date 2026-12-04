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
    r.with_mut(|__v| {
        __v.prefix_inc();
    });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn total_2(v: Ptr<Vec<i32>>) -> i32 {
    let mut s: i32 = 0;
    'loop_: for x in IterRange::new(v.decay().begin(), v.decay().end()) {
        let mut x: i32 = (x.iter_deref().read());
        s += x;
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultInitializable,
    Copyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub side: i32,
}
impl Default for Square {
    fn default() -> Self {
        { Square { side: 2 } }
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
    ({ inc_1(ref_.as_pointer()) });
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
    let vec_: Value<Vec<i32>> = Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(1)).as_pointer().clone()))
            .collect(),
    ));
    let four: Value<i32> = Rc::new(RefCell::new(4));
    CopyConstructible::push_copied(&vec_.as_pointer(), four.as_pointer());
    (*vec_.borrow_mut())[0_usize] = ({ (*vec_.borrow())[3_usize] } + 1);
    (*vec_.borrow_mut())[1_usize].postfix_inc();
    assert!(
        ({
            (((*vec_.borrow()).len() == 4_usize) && ({ (*vec_.borrow())[0_usize] } == 5))
                && ({ (*vec_.borrow())[1_usize] } == 2)
        })
    );
    let high: Value<i32> = Rc::new(RefCell::new(3));
    let mut low: i32 = {
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(2));
        (if ConvertibleTo::<bool>::convert_value(<i32 as LessThanComparable>::less(
            LvalueRef::<Const<i32>>::bind(__tmp_0.as_pointer().clone()),
            LvalueRef::<Const<i32>>::bind(high.as_pointer().clone()),
        )) {
            __tmp_0.as_pointer()
        } else {
            high.as_pointer()
        }
        .read())
    };
    assert!((low == 2));
    let by_ref: Value<Vec<i32>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(3)).as_pointer().clone()))
            .collect(),
    ));
    assert!((({ total_2(by_ref.as_pointer(),) }) == 6));
    let elem_ptr: Value<Vec<i32>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0)).as_pointer().clone()))
            .collect(),
    ));
    ({ set_0((elem_ptr.decay().offset(1_usize)), 7) });
    assert!(({ (*elem_ptr.borrow())[1_usize] } == 7));
    let data: Value<Vec<i32>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0)).as_pointer().clone()))
            .collect(),
    ));
    ({ set_0(data.decay(), 8) });
    assert!(({ (*data.borrow())[0_usize] } == 8));
    let square: Value<Square> = Rc::new(RefCell::new(<Square>::default()));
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
