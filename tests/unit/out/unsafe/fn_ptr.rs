#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn my_foo_0(mut p: *mut ::libc::c_void) -> i32 {
    return (*(p as *mut i32));
}
pub unsafe fn foo_1(
    mut fn_: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
    mut pi: *mut i32,
) -> i32 {
    return (fn_).unwrap()((pi as *mut ::libc::c_void));
}
pub unsafe fn twice_2(mut x: u64) -> u64 {
    return (x).wrapping_mul(2_u64);
}
pub unsafe fn twice_in_place_3(x: LvalueRef<u64>) -> u64 {
    let x = (x.as_ptr() as *mut u64);
    (*x) = (*x).wrapping_mul(2_u64);
    return (*x);
}
pub unsafe fn ret_size_4(mut v: i32) -> usize {
    return (((v) + (1)) as usize);
}
pub unsafe fn call_fn_5(mut f: Option<unsafe fn(i32) -> usize>, mut v: i32) -> usize {
    return ((f).unwrap()(v)).wrapping_mul(2_usize);
}
pub unsafe fn identity_hash_6(mut v: bool) -> usize {
    return (v as usize);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct HashHolder_unsigned_long__ptr__bool__ {
    pub h: Option<unsafe fn(bool) -> u64>,
}
impl HashHolder_unsigned_long__ptr__bool__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        h: LvalueRef<Const<Option<unsafe fn(bool) -> u64>>>,
    ) {
        let h = (h.as_ptr() as *const Option<unsafe fn(bool) -> u64>);
        (&raw mut (*this).h).write((*h));
    }
}
pub static mut total_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn add_to_total_8(mut x: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)) += x;
}
pub unsafe fn pair_sum_9(p: ParameterObject<(i32, i32)>) -> i32 {
    let p = (p.as_ptr() as *mut (i32, i32));
    return ((*(((&raw const (*(p as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
        as *mut i32))
        + (*(((&raw const (*(p as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32)));
}
pub unsafe fn string_size_10(s: ParameterObject<Vec<libc::c_char>>) -> usize {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    return ((*s).len() - 1);
}
pub unsafe fn vector_sum_11(v: ParameterObject<CxxVector<i32>>) -> i32 {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    return ((CxxVector::element((v).bind_lvalue(), (0_usize)).read())
        + (CxxVector::element((v).bind_lvalue(), (1_usize)).read()));
}
pub unsafe fn is_less_12(mut o: libcc2rs::StrongOrdering) -> bool {
    return libcc2rs::is_lt((o));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut fn_: Option<unsafe fn(*mut ::libc::c_void) -> i32> = None;
    assert!(((fn_).is_none()));
    assert!(((fn_) != (Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> i32))));
    fn_ = Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> i32);
    assert!((!((fn_).is_none())));
    assert!(((fn_) == (Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> i32))));
    let mut a: i32 = 10;
    assert!(((foo_1(fn_, (&mut a as *mut i32),)) == (a)));
    let mut ul_fn: Option<unsafe fn(u64) -> u64> = (Some(twice_2 as unsafe fn(u64) -> u64));
    let mut n: usize = 21_usize;
    let mut r: usize = ((ul_fn).unwrap()((n as u64)) as usize);
    assert!(((r) == (42_usize)));
    let mut ul_ref_fn: Option<unsafe fn(LvalueRef<u64>) -> u64> =
        (Some(twice_in_place_3 as unsafe fn(LvalueRef<u64>) -> u64));
    let mut m: usize = 21_usize;
    let mut q: usize =
        ((ul_ref_fn).unwrap()(LvalueRef::bind(&mut *(&raw mut m).cast::<u64>())) as usize);
    assert!(((q) == (42_usize)));
    assert!(((m) == (42_usize)));
    assert!(((call_fn_5(Some(ret_size_4 as unsafe fn(i32) -> usize), 3,)) == (8_usize)));
    object!(hh, (HashHolder_unsigned_long__ptr__bool__), |hh| {
        temporary!(__tmp_0: Option<unsafe fn(bool ,) -> u64 > = ZeroInitialization::zero_init());
        HashHolder_unsigned_long__ptr__bool__::constructor_1(
            hh,
            LvalueRef::bind(temporary!(
                __tmp_0 = std::mem::transmute::<
                    Option<unsafe fn(bool) -> usize>,
                    Option<unsafe fn(bool) -> u64>,
                >(Some(identity_hash_6 as unsafe fn(bool) -> usize))
            )),
        )
    });
    assert!((((hh.h).unwrap()(true,)) == (1_u64)));
    let mut handler: Option<unsafe fn(i32)> = Some(add_to_total_8 as unsafe fn(i32));
    (handler).unwrap()(2);
    (handler).unwrap()(3);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)) == (5)));
    let mut pf: Option<unsafe fn(ParameterObject<(i32, i32)>) -> i32> =
        Some(pair_sum_9 as unsafe fn(ParameterObject<(i32, i32)>) -> i32);
    {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1 = ((1), (2)));
                (pf).unwrap()(ParameterObject::bind(&mut __tmp_1))
            }) == (3))
        )
    };
    let mut sf: Option<unsafe fn(ParameterObject<Vec<libc::c_char>>) -> usize> =
        Some(string_size_10 as unsafe fn(ParameterObject<Vec<libc::c_char>>) -> usize);
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_2 = std::slice::from_raw_parts(
                        (c"abc".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                (sf).unwrap()(ParameterObject::bind(&mut __tmp_2))
            }) == (3_usize))
        )
    };
    let mut vf: Option<unsafe fn(ParameterObject<CxxVector<i32>>) -> i32> =
        Some(vector_sum_11 as unsafe fn(ParameterObject<CxxVector<i32>>) -> i32);
    {
        temporary!(__tmp_3: CxxVector<i32> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_3,
                    Constructor::construct(
                        (&raw mut __tmp_3),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                                .bind_parameter_object(),
                        )
                    )
                );
                (vf).unwrap()(ParameterObject::bind(&mut __tmp_3))
            }) == (3))
        )
    };
    let mut of: Option<unsafe fn(libcc2rs::StrongOrdering) -> bool> =
        Some(is_less_12 as unsafe fn(libcc2rs::StrongOrdering) -> bool);
    assert!(
        ((of).unwrap()(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(1),
            &(2)
        )),))
    );
    assert!(
        (!((of).unwrap()(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(2),
            &(1)
        )),)))
    );
    let mut o: libcc2rs::StrongOrdering =
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(1), &(2)));
    let mut op: *mut libcc2rs::StrongOrdering = (&mut o as *mut libcc2rs::StrongOrdering);
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((*op));
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::StrongOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_7);
}
