#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub lo: u16,
    pub hi: u16,
}
impl Pair {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const Pair);
        return ((((*this).lo as i32) + ((*this).hi as i32)) as u32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct WithArray {
    pub tag: i32,
    pub arr: [i32; 2],
}
pub unsafe fn add1_0(mut x: i32) -> i32 {
    return ((x) + (1));
}
pub unsafe fn as_u32_1(x: LvalueRef<i32>) -> LvalueRef<u32> {
    let x = (x.as_ptr() as *mut i32);
    return LvalueRef::bind(((x) as *mut u32));
}
pub unsafe fn only_read_2() -> u32 {
    let mut x: i32 = -1_i32;
    return (*((&mut x as *mut i32) as *mut u32));
}
pub unsafe fn take_arr_ref_3(a: *mut [u32; 2]) -> u32 {
    return ((*a)[(0) as usize]).wrapping_add((*a)[(1) as usize]);
}
pub unsafe fn ret_arr_ref_4(a: *mut [i32; 2]) -> *mut [u32; 2] {
    return ((a) as *mut [u32; 2]);
}
pub unsafe fn subscript_ptr_casts_on_arr_ref_5(a: *mut [i32; 2], ca: *const [i32; 2]) -> u32 {
    let mut u: u32 = (*((*a).as_mut_ptr() as *mut u32).offset((1) as isize));
    let mut s: i32 = (*((*a).as_mut_ptr()).cast_const().offset((1) as isize));
    let mut c: i32 = (*(*ca).as_ptr().offset((1) as isize));
    (*((*a).as_mut_ptr() as *mut u32).offset((0) as isize)) = 77_u32;
    return ((u).wrapping_add((s as u32))).wrapping_add((c as u32));
}
pub static mut side_count_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn counted_ref_7(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = (x.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)).prefix_inc();
    return LvalueRef::bind(x);
}
pub unsafe fn counted_arr_8(a: *mut [i32; 2]) -> *mut [i32; 2] {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)).prefix_inc();
    return a;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = -1_i32;
    let u: *mut u32 = ((&mut x as *mut i32) as *mut u32);
    assert!(((*u) == (4294967295_u32)));
    (*u) = 42_u32;
    assert!(((x) == (42)));
    (*((&mut x as *mut i32) as *mut u32)) = 7_u32;
    assert!((((x) == (7)) && ((*u) == (7_u32))));
    (*((&mut x as *mut i32) as *mut u32)) =
        (*((&mut x as *mut i32) as *mut u32)).wrapping_add(3_u32);
    assert!(((x) == (10)));
    (*((&mut x as *mut i32) as *mut u32)).prefix_inc();
    assert!(((x) == (11)));
    let mut up: *mut u32 = ((&mut x as *mut i32) as *mut u32);
    assert!(((*up) == (11_u32)));
    assert!(((only_read_2()) == (4294967295_u32)));
    (*((as_u32_1(LvalueRef::bind(&mut x))).as_ptr() as *mut u32)) = 99_u32;
    assert!(((x) == (99)));
    let cx: i32 = -3_i32;
    let cu: *const u32 = ((&cx as *const i32) as *const u32);
    assert!(((*cu) == (4294967293_u32)));
    assert!(((*((&cx as *const i32) as *const u32)) == (4294967293_u32)));
    let rv: *mut u32 = ((&mut x as *mut i32) as *mut u32);
    assert!(((*rv) == (99_u32)));
    (*rv) = 123_u32;
    assert!(((x) == (123)));
    let mut packed: u32 = 305419896_u32;
    let first_byte: *mut u8 = ((&mut packed as *mut u32) as *mut u8);
    assert!((((*first_byte) as i32) == (120)));
    (*first_byte) = 153_u8;
    assert!(((packed) == (305419929_u32)));
    let pr: *mut Pair = ((&mut packed as *mut u32) as *mut Pair);
    assert!(((((*pr).lo as i32) == (22169)) && (((*pr).hi as i32) == (4660))));
    assert!(
        ((Pair::sum(LvalueRef::bind(&raw const (*pr)),))
            == ((22169_u32 as u32).wrapping_add((4660_u32 as u32))))
    );
    (*pr).hi = 171_u16;
    assert!(((packed) == (11228825_u32)));
    let mut copy: Pair = (*((&mut packed as *mut u32) as *mut Pair));
    assert!((((copy.lo as i32) == (22169)) && ((copy.hi as i32) == (171))));
    assert!((((*((&mut packed as *mut u32) as *mut Pair)).lo as i32) == (22169)));
    (*((&mut packed as *mut u32) as *mut Pair)).lo = 205_u16;
    assert!(((packed) == (11206861_u32)));
    let mut a: i32 = 12;
    let mut b: i32 = 34;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let vp: *mut *mut ::libc::c_void = ((&mut pa as *mut *mut i32) as *mut *mut ::libc::c_void);
    assert!(((*((*vp) as *mut i32)) == (12)));
    (*vp) = ((&mut b as *mut i32) as *mut ::libc::c_void);
    assert!(((*pa) == (34)));
    let pa2: *mut *mut i32 = ((vp) as *mut *mut i32);
    assert!(((*(*pa2)) == (34)));
    let mut arr: [i32; 2] = [10, 20];
    let uarr: *mut [u32; 2] = ((&mut arr as *mut [i32; 2]) as *mut [u32; 2]);
    assert!(((((*uarr)[(0) as usize]) == (10_u32)) && (((*uarr)[(1) as usize]) == (20_u32))));
    (*uarr)[(1) as usize] = 30_u32;
    assert!(((arr[(1) as usize]) == (30)));
    assert!(((take_arr_ref_3(((&mut arr as *mut [i32; 2]) as *mut [u32; 2]),)) == (40_u32)));
    (*ret_arr_ref_4(&mut arr))[(0) as usize] = 15_u32;
    assert!(((arr[(0) as usize]) == (15)));
    (*((&mut arr as *mut [i32; 2]) as *mut [u32; 2]))[(1) as usize] = 35_u32;
    assert!(((arr[(1) as usize]) == (35)));
    let mut decayed: *mut u32 = (*((&mut arr as *mut [i32; 2]) as *mut [u32; 2])).as_mut_ptr();
    assert!(
        (((*decayed.offset((0) as isize)) == (15_u32))
            && ((*decayed.offset((1) as isize)) == (35_u32)))
    );
    assert!(
        (((*(&raw const (*((&mut arr as *mut [i32; 2]) as *const [u32; 2]))).cast_mut())
            [(1) as usize])
            == (35_u32))
    );
    assert!(
        ((({
            let _a: *mut [i32; 2] = &mut arr;
            let _ca: *const [i32; 2] = &arr;
            subscript_ptr_casts_on_arr_ref_5(_a, _ca)
        }) == (105_u32))
            && ((arr[(0) as usize]) == (77)))
    );
    let mut arrp: *mut i32 = arr.as_mut_ptr();
    assert!(
        ((*(*((&mut arrp as *mut *mut i32) as *mut *mut u32)).offset((1) as isize)) == (35_u32))
    );
    (*((&mut arrp as *mut *mut i32) as *mut *mut u32)) =
        (*((&mut arrp as *mut *mut i32) as *mut *mut u32)).wrapping_add((1 as i32) as usize);
    assert!(((*arrp) == (35)));
    (*((&mut arrp as *mut *mut i32) as *mut *mut u32)) =
        (*((&mut arrp as *mut *mut i32) as *mut *mut u32)).wrapping_sub((1 as i32) as usize);
    assert!(((*arrp) == (77)));
    let mut word: u32 = 67305985_u32;
    let bytes: *mut [u8; 4] = ((&mut word as *mut u32) as *mut [u8; 4]);
    assert!(
        ((((((*bytes)[(0) as usize] as i32) == (1)) && (((*bytes)[(1) as usize] as i32) == (2)))
            && (((*bytes)[(2) as usize] as i32) == (3)))
            && (((*bytes)[(3) as usize] as i32) == (4)))
    );
    (*bytes)[(2) as usize] = 170_u8;
    assert!(((word) == (78250497_u32)));
    (*((&mut word as *mut u32) as *mut [u8; 4]))[(1) as usize] = 187_u8;
    assert!(((word) == (78297857_u32)));
    assert!(
        (((*(&raw const (*((&mut word as *mut u32) as *const [u8; 4]))).cast_mut())[(1) as usize]
            as i32)
            == (187))
    );
    let bs: *const [u8; 4] = ((c"abc".as_ptr().cast::<[libc::c_char; 4]>()) as *const [u8; 4]);
    assert!(
        ((((((*bs)[(0) as usize] as i32) == (('a' as libc::c_char) as i32))
            && (((*bs)[(1) as usize] as i32) == (('b' as libc::c_char) as i32)))
            && (((*bs)[(2) as usize] as i32) == (('c' as libc::c_char) as i32)))
            && (((*bs)[(3) as usize] as i32) == (0)))
    );
    let pbs: *const [u8; 4] = ((c"abc".as_ptr().cast::<[libc::c_char; 4]>()) as *const [u8; 4]);
    assert!(
        ((((*pbs)[(0) as usize] as i32) == (('a' as libc::c_char) as i32))
            && (((*pbs)[(3) as usize] as i32) == (0)))
    );
    assert!(
        (((*(*((c"abc".as_ptr().cast::<[libc::c_char; 4]>()) as *const [u8; 4]))
            .as_ptr()
            .offset((1) as isize)) as i32)
            == (('b' as libc::c_char) as i32))
    );
    let wbs: *const [u8; 4] = ((&[97 as u16, 0 as u16] as *const [u16; 2]) as *const [u8; 4]);
    assert!(
        ((((((*wbs)[(0) as usize] as i32) == (('a' as libc::c_char) as i32))
            && (((*wbs)[(1) as usize] as i32) == (0)))
            && (((*wbs)[(2) as usize] as i32) == (0)))
            && (((*wbs)[(3) as usize] as i32) == (0)))
    );
    let mut wa: WithArray = WithArray {
        tag: 7,
        arr: [100, 200],
    };
    let wa_arr: *mut [u32; 2] = ((&mut wa.arr as *mut [i32; 2]) as *mut [u32; 2]);
    assert!(((((*wa_arr)[(0) as usize]) == (100_u32)) && (((*wa_arr)[(1) as usize]) == (200_u32))));
    (*wa_arr)[(0) as usize] = 111_u32;
    assert!(((wa.arr[(0) as usize]) == (111)));
    let wa0: *mut u32 = ((&mut wa.arr as *mut [i32; 2]) as *mut u32);
    (*wa0) = 112_u32;
    assert!(((wa.arr[(0) as usize]) == (112)));
    let cstyle: *mut u32 = ((&mut x as *mut i32) as *mut u32);
    (*cstyle) = 200_u32;
    assert!(((x) == (200)));
    (*((&mut x as *mut i32) as *mut u32)) = 201_u32;
    assert!(((x) == (201)));
    let mut cp: *const i32 = (&mut x as *mut i32).cast_const();
    (*((&raw const (*cp)) as *mut u32)) = 205_u32;
    assert!(((x) == (205)));
    let cptr_ref: *mut u32 = ((&raw const (*cp)) as *mut u32);
    (*cptr_ref) = 206_u32;
    assert!(((x) == (206)));
    let cr: *const i32 = &x;
    (*((&raw const (*cr)) as *mut u32)) = 207_u32;
    assert!(((x) == (207)));
    let cref_ref: *mut u32 = ((&raw const (*cr)) as *mut u32);
    (*cref_ref) = 208_u32;
    assert!(((x) == (208)));
    let func_cast: *mut u32 = ((&mut x as *mut i32) as *mut u32);
    (*func_cast) = 202_u32;
    assert!(((x) == (202)));
    (*((&mut x as *mut i32) as *mut u32)) = 203_u32;
    assert!(((x) == (203)));
    let roundtrip: *mut i32 = (((&mut x as *mut i32) as *mut u32) as *mut i32);
    (*roundtrip) = 204;
    assert!(((x) == (204)));
    let fvoid: Option<unsafe fn()> = std::mem::transmute::<
        Option<unsafe fn(i32) -> i32>,
        Option<unsafe fn()>,
    >(Some(add1_0 as unsafe fn(i32) -> i32));
    let fback: Option<unsafe fn(i32) -> i32> =
        std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(fvoid);
    assert!((((fback).unwrap()(41,)) == (42)));
    assert!(
        (((std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(fvoid))
            .unwrap()(99,))
            == (100))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)) = 0;
    match (
        { 1_u32 },
        &mut (*(((counted_ref_7(LvalueRef::bind(&mut a))).as_ptr() as *mut i32) as *mut u32)),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)) == (1)) && ((a) == (13)))
    );
    (*(((counted_ref_7(LvalueRef::bind(&mut a))).as_ptr() as *mut i32) as *mut u32)).prefix_inc();
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)) == (2)) && ((a) == (14)))
    );
    &((*((counted_arr_8(&mut arr)) as *mut [u32; 2]))[(1) as usize]);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_6)) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const side_count_6);
}
