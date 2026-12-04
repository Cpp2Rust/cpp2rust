extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Holder {
    pub ref_: *mut Vec<i32>,
    pub vec_: Vec<i32>,
}
pub unsafe fn pick_0(a: *mut Vec<i32>, b: *mut Vec<i32>, mut first: bool) -> *mut Vec<i32> {
    return if first { (a) } else { (b) };
}
pub unsafe fn sum_1(v: *const Vec<i32>) -> i32 {
    let mut total: i32 = 0;
    {
        let mut it: UnsafeRandomAccessIterator<i32> = (*v).begin();
        'loop_: while ConvertibleToUnsafe::<bool>::convert_value(
            WeaklyEqualityComparableWithUnsafe::not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const it),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                    &raw const (*v).end(),
                ),
            ),
        ) {
            'for_body: {
                total += (*it.iter_deref());
            }
            {
                it.iter_inc();
            };
        }
    }
    return ((total) + ((&(*v))[0_usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::from([1, 2, 3]);
    let mut h: Holder = Holder {
        ref_: &mut v,
        vec_: Vec::from([4, 5]),
    };
    assert!(((*(*h.ref_).as_mut_ptr()) == (1)));
    (&mut (*h.ref_))[0] = 9;
    assert!(((v[(0_usize)]) == (9)));
    (&mut (*h.ref_))[0] = 1;
    assert!(
        ((*{
            let __n = h.vec_.len() - 1;
            &mut h.vec_[__n]
        }) == (5))
    );
    let mut p: *mut Vec<i32> = (&mut h.vec_ as *mut Vec<i32>);
    assert!(((*(*p).as_mut_ptr()) == (4)));
    (&mut (*(unsafe { pick_0(&mut v, &mut h.vec_, false) })))[0] = 7;
    assert!(((h.vec_[(0_usize)]) == (7)));
    let mut m: UnsafeMap<i32, (i32, Vec<i32>)> = UnsafeMap::new();
    {
        let mut __tmp_0: i32;
        {
            let mut __tmp_1: i32 = 8;
            (*{
                __tmp_0 = 1;
                &raw mut (*m.subscript_move(
                    &mut __tmp_0,
                    |__k| cpp_move_unsafe!(__k),
                    || Default::default(),
                ))
            })
            .push_moved(&mut __tmp_1)
        }
    };
    {
        let mut __tmp_2: i32;
        assert!(
            ((*(*{
                __tmp_2 = 1;
                &raw mut (*m.subscript_move(
                    &mut __tmp_2,
                    |__k| cpp_move_unsafe!(__k),
                    || Default::default(),
                ))
            })
            .begin()
            .iter_deref())
                == (8))
        )
    };
    let c: *const Vec<i32> = &v;
    assert!((((&(*c))[2_usize]) == (3)));
    assert!(((unsafe { sum_1(&v,) }) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
