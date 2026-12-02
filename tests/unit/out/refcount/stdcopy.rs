extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let input: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let output: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_0 = { input.decay().offset((3) as isize) };
        let mut __first = input.decay();
        let mut __out = output.decay();
        while __first != __tmp_0 {
            __out.iter_deref().write((__first.iter_deref().read()));
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let widened: Value<Vec<i64>> = Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_i64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let mut __tmp_1 = { input.decay().offset((3) as isize) };
        let mut __first = input.decay();
        let mut __out = widened.decay().begin();
        while __first != __tmp_1 {
            __out
                .iter_deref()
                .write(((__first.iter_deref().read()) as i64));
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ (*widened.borrow())[0_usize] } == 1_i64) && ({ (*widened.borrow())[2_usize] } == 3_i64)
    );
    let constructed: Value<Vec<Degrees>> = Rc::new(RefCell::new({
        let __tmp_3: Value<Degrees> = Rc::new(RefCell::new(<Degrees>::zero_init()));
        match ({
            DegreesImpl::construct(&__tmp_3.as_pointer(), 0);
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => (0..3_usize)
                .map(|_| copy_constructed((__tmp_2).clone().clone()))
                .collect(),
        }
    }));
    {
        let mut __tmp_4 = { input.decay().offset((3) as isize) };
        let mut __first = input.decay();
        let mut __out = constructed.decay().begin();
        while __first != __tmp_4 {
            __out
                .iter_deref()
                .write(<Degrees as CppFrom<i32>>::cpp_from(__first.iter_deref()));
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ { (*constructed.borrow())[0_usize] }.value } == 1)
            && ({ { (*constructed.borrow())[2_usize] }.value } == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::new([7_i64, 8_i64])));
    let floating: Value<Vec<f64>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_f64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let mut __tmp_5 = { wide.decay().offset((2) as isize) };
        let mut __first = wide.decay();
        let mut __out = floating.decay().begin();
        while __first != __tmp_5 {
            __out
                .iter_deref()
                .write(((__first.iter_deref().read()) as f64));
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(({ (*floating.borrow())[1_usize] } == 8_f64));
    return 0;
}
pub trait DegreesImpl {
    fn construct(&self, v: i32);
}
impl DegreesImpl for Ptr<Degrees> {
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub fn __cpp2rust_init_globals() {}
