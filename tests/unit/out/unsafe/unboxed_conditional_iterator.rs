extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn median_0(mut w: i32, mut n: i32, mut nw: i32) -> i32 {
    let mx: i32 = if ((w) > (n)) { w } else { n };
    let mn: i32 = (((w) + (n)) - (mx));
    if ((nw) > (mx)) {
        return mn;
    } else if ((nw) < (mn)) {
        return mx;
    }
    return (((n) + (w)) - (nw));
}
pub unsafe fn at_least_1(mut w: i32, mut lo: i32) -> i32 {
    let bound: i32 = lo;
    return if ((w) > (bound)) { w } else { bound };
}
pub unsafe fn assign_2(mut c: bool, mut v: i32) -> i32 {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    (*if c {
        (&mut a as *mut i32)
    } else {
        (&mut b as *mut i32)
    }) = v;
    (*if c {
        (&mut a as *mut i32)
    } else {
        (&mut b as *mut i32)
    })
    .prefix_inc();
    return (((a) * (10)) + (b));
}
pub unsafe fn lehmer_3(mut sigma: *const u32, mut len: u32, mut code: *mut u32) {
    let mut items: Vec<u32> = Vec::from_fn((len as usize), |_| 0_u32);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                items[(i as usize)] = i;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                let mut it: UnsafeRandomAccessIterator<u32> = {
                    let mut __tmp_0 = { items.begin() };
                    let mut __tmp_1 = { items.end() };
                    let mut __it = (__tmp_0).clone();
                    while ConvertibleToUnsafe::<bool>::convert_value(<UnsafeRandomAccessIterator<
                        u32,
                    >>::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u32>>>::bind(
                            &raw const __it,
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u32>>>::bind(
                            &raw const __tmp_1,
                        ),
                    )) && !ConvertibleToUnsafe::<bool>::convert_value(<u32>::equal(
                        LvalueRefUnsafe::<Const<u32>>::bind(__it.iter_deref()),
                        LvalueRefUnsafe::<Const<u32>>::bind(
                            &raw const (*sigma.offset((i) as isize)),
                        ),
                    )) {
                        __it.iter_inc();
                    }
                    __it
                };
                assert!(ConvertibleToUnsafe::<bool>::convert_value(
                    WeaklyEqualityComparableWithUnsafe::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u32>>>::bind(
                            &raw const it
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u32>>>::bind(
                            &raw const items.end()
                        ),
                    )
                ));
                (*code.offset((i) as isize)) = ((it.iter_distance(&items.begin())) as u32);
                {
                    let mut __tmp_2 = { <UnsafeRandomAccessIterator<u32>>::from((it).clone()) };
                    let pos = __tmp_2
                        .iter_distance(&UnsafeRandomAccessIterator::Vec(items.as_mut_ptr()))
                        as usize;
                    items.remove(pos);
                    (__tmp_2).clone()
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn sum_4(v: *mut Vec<i32>) -> i32 {
    let mut s: i32 = 0;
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
                s += (*it.iter_deref());
            }
            {
                it.iter_inc();
            };
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((unsafe { median_0(1, 5, 7,) }) == (1)));
    assert!(((unsafe { median_0(1, 5, 0,) }) == (5)));
    assert!(((unsafe { median_0(1, 5, 3,) }) == (3)));
    assert!(((unsafe { at_least_1(1, 3,) }) == (3)));
    assert!(((unsafe { at_least_1(4, 3,) }) == (4)));
    assert!(((unsafe { assign_2(true, 5,) }) == (62)));
    assert!(((unsafe { assign_2(false, 5,) }) == (16)));
    let mut sigma: [u32; 4] = [2_u32, 0_u32, 3_u32, 1_u32];
    let mut code: [u32; 4] = [0_u32; 4];
    (unsafe { lehmer_3((sigma.as_mut_ptr()).cast_const(), 4_u32, code.as_mut_ptr()) });
    assert!(
        ((((code[(0) as usize]) == (2_u32)) && ((code[(1) as usize]) == (0_u32)))
            && ((code[(2) as usize]) == (1_u32)))
            && ((code[(3) as usize]) == (0_u32))
    );
    let mut v: Vec<i32> = Vec::from([1, 2, 3]);
    assert!(((unsafe { sum_4(&mut v,) }) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
