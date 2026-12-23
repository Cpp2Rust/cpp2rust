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
pub unsafe fn as_u32_0(x: LvalueRef<i32>) -> LvalueRef<u32> {
    let x = (x.as_ptr() as *mut i32);
    return LvalueRef::bind((&raw mut (*x) as *mut u32));
}
pub unsafe fn only_read_1() -> u32 {
    let mut x: i32 = -1_i32;
    return (*(&raw mut x as *mut u32));
}
pub unsafe fn take_arr_ref_2(a: *mut [u32; 2]) -> u32 {
    return ((*a)[(0) as usize]).wrapping_add((*a)[(1) as usize]);
}
pub unsafe fn ret_arr_ref_3(a: *mut [i32; 2]) -> *mut [u32; 2] {
    return (&raw mut (*a) as *mut [u32; 2]);
}
pub unsafe fn subscript_ptr_casts_on_arr_ref_4(a: *mut [i32; 2], ca: *const [i32; 2]) -> u32 {
    let mut u: u32 = (*((*a).as_mut_ptr() as *mut u32).offset((1) as isize));
    let mut s: i32 = (*((*a).as_mut_ptr()).cast_const().offset((1) as isize));
    let mut c: i32 = (*((*ca).as_ptr()).cast_mut().offset((1) as isize));
    (*((*a).as_mut_ptr() as *mut u32).offset((0) as isize)) = 77_u32;
    return ((u).wrapping_add((s as u32))).wrapping_add((c as u32));
}
pub static mut side_count_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn counted_ref_6(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = (x.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)).prefix_inc();
    return LvalueRef::bind(x);
}
pub unsafe fn counted_arr_7(a: *mut [i32; 2]) -> *mut [i32; 2] {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)).prefix_inc();
    return a;
}
pub unsafe fn test_reference_casts_8() {
    let mut x: i32 = -1_i32;
    let u: *mut u32 = (&raw mut x as *mut u32);
    assert!(((*u) == (4294967295_u32)));
    (*u) = 42_u32;
    assert!(((x) == (42)));
    (*(&raw mut x as *mut u32)) = 7_u32;
    assert!((((x) == (7)) && ((*u) == (7_u32))));
    (*(&raw mut x as *mut u32)) = (*(&raw mut x as *mut u32)).wrapping_add(3_u32);
    assert!(((x) == (10)));
    (*(&raw mut x as *mut u32)).prefix_inc();
    assert!(((x) == (11)));
    let mut up: *mut u32 = (&raw mut x as *mut u32);
    assert!(((*up) == (11_u32)));
    assert!(((only_read_1()) == (4294967295_u32)));
    (*((as_u32_0(LvalueRef::bind(&mut x))).as_ptr() as *mut u32)) = 99_u32;
    assert!(((x) == (99)));
    let cx: i32 = -3_i32;
    let cu: *const u32 = (&raw const cx as *const u32);
    assert!(((*cu) == (4294967293_u32)));
    assert!(((*(&raw const cx as *const u32)) == (4294967293_u32)));
    let rv: *mut u32 = (&raw mut x as *mut u32);
    assert!(((*rv) == (99_u32)));
    (*rv) = 123_u32;
    assert!(((x) == (123)));
    let mut packed: u32 = 305419896_u32;
    let first_byte: *mut u8 = (&raw mut packed as *mut u8);
    assert!((((*first_byte) as i32) == (120)));
    (*first_byte) = 153_u8;
    assert!(((packed) == (305419929_u32)));
    let pr: *mut Pair = (&raw mut packed as *mut Pair);
    assert!(((((*pr).lo as i32) == (22169)) && (((*pr).hi as i32) == (4660))));
    assert!(
        ((Pair::sum(LvalueRef::bind(&raw const (*pr)),))
            == ((22169_u32 as u32).wrapping_add((4660_u32 as u32))))
    );
    (*pr).hi = 171_u16;
    assert!(((packed) == (11228825_u32)));
    let mut copy: Pair = (*(&raw mut packed as *mut Pair));
    assert!((((copy.lo as i32) == (22169)) && ((copy.hi as i32) == (171))));
    assert!((((*(&raw mut packed as *mut Pair)).lo as i32) == (22169)));
    (*(&raw mut packed as *mut Pair)).lo = 205_u16;
    assert!(((packed) == (11206861_u32)));
    let mut a: i32 = 12;
    let mut b: i32 = 34;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let vp: *mut *mut ::libc::c_void = (&raw mut pa as *mut *mut ::libc::c_void);
    assert!(((*((*vp) as *mut i32)) == (12)));
    (*vp) = ((&mut b as *mut i32) as *mut ::libc::c_void);
    assert!(((*pa) == (34)));
    let pa2: *mut *mut i32 = (&raw mut (*vp) as *mut *mut i32);
    assert!(((*(*pa2)) == (34)));
    let mut arr: [i32; 2] = [10, 20];
    let uarr: *mut [u32; 2] = (&raw mut arr as *mut [u32; 2]);
    assert!(((((*uarr)[(0) as usize]) == (10_u32)) && (((*uarr)[(1) as usize]) == (20_u32))));
    (*uarr)[(1) as usize] = 30_u32;
    assert!(((arr[(1) as usize]) == (30)));
    assert!(((take_arr_ref_2((&raw mut arr as *mut [u32; 2]),)) == (40_u32)));
    (*ret_arr_ref_3(&mut arr))[(0) as usize] = 15_u32;
    assert!(((arr[(0) as usize]) == (15)));
    (*(&raw mut arr as *mut [u32; 2]))[(1) as usize] = 35_u32;
    assert!(((arr[(1) as usize]) == (35)));
    let mut decayed: *mut u32 = (*(&raw mut arr as *mut [u32; 2])).as_mut_ptr();
    assert!(
        (((*decayed.offset((0) as isize)) == (15_u32))
            && ((*decayed.offset((1) as isize)) == (35_u32)))
    );
    assert!(
        (((*(&raw const (*(&raw mut arr as *const [u32; 2])) as *mut [u32; 2]))[(1) as usize])
            == (35_u32))
    );
    assert!(
        ((({
            let _a: *mut [i32; 2] = &mut arr;
            let _ca: *const [i32; 2] = &arr;
            subscript_ptr_casts_on_arr_ref_4(_a, _ca)
        }) == (105_u32))
            && ((arr[(0) as usize]) == (77)))
    );
    let mut arrp: *mut i32 = arr.as_mut_ptr();
    assert!(((*(*(&raw mut arrp as *mut *mut u32)).offset((1) as isize)) == (35_u32)));
    (*(&raw mut arrp as *mut *mut u32)) =
        (*(&raw mut arrp as *mut *mut u32)).wrapping_add((1 as i32) as usize);
    assert!(((*arrp) == (35)));
    (*(&raw mut arrp as *mut *mut u32)) =
        (*(&raw mut arrp as *mut *mut u32)).wrapping_sub((1 as i32) as usize);
    assert!(((*arrp) == (77)));
    let mut word: u32 = 67305985_u32;
    let bytes: *mut [u8; 4] = (&raw mut word as *mut [u8; 4]);
    assert!(
        ((((((*bytes)[(0) as usize] as i32) == (1)) && (((*bytes)[(1) as usize] as i32) == (2)))
            && (((*bytes)[(2) as usize] as i32) == (3)))
            && (((*bytes)[(3) as usize] as i32) == (4)))
    );
    (*bytes)[(2) as usize] = 170_u8;
    assert!(((word) == (78250497_u32)));
    (*(&raw mut word as *mut [u8; 4]))[(1) as usize] = 187_u8;
    assert!(((word) == (78297857_u32)));
    assert!(
        (((*(&raw const (*(&raw mut word as *const [u8; 4])) as *mut [u8; 4]))[(1) as usize]
            as i32)
            == (187))
    );
    let bs: *const [u8; 4] = (c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [u8; 4]);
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
        (((*(c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [u8; 4]))[(1) as usize] as i32)
            == (('b' as libc::c_char) as i32))
    );
    let wbs: *const [u8; 4] = (&[97 as u16, 0 as u16] as *const [u16; 2] as *const [u8; 4]);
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
    let wa_arr: *mut [u32; 2] = (&raw mut wa.arr as *mut [u32; 2]);
    assert!(((((*wa_arr)[(0) as usize]) == (100_u32)) && (((*wa_arr)[(1) as usize]) == (200_u32))));
    (*wa_arr)[(0) as usize] = 111_u32;
    assert!(((wa.arr[(0) as usize]) == (111)));
    let wa0: *mut u32 = (&raw mut wa.arr as *mut u32);
    (*wa0) = 112_u32;
    assert!(((wa.arr[(0) as usize]) == (112)));
    let cstyle: *mut u32 = (&raw mut x as *mut u32);
    (*cstyle) = 200_u32;
    assert!(((x) == (200)));
    (*(&raw mut x as *mut u32)) = 201_u32;
    assert!(((x) == (201)));
    let mut cp: *const i32 = (&mut x as *mut i32).cast_const();
    (*(&raw const (*cp) as *mut u32)) = 205_u32;
    assert!(((x) == (205)));
    let cptr_ref: *mut u32 = (&raw const (*cp) as *mut u32);
    (*cptr_ref) = 206_u32;
    assert!(((x) == (206)));
    let cr: *const i32 = &x;
    (*(&raw const (*cr) as *mut u32)) = 207_u32;
    assert!(((x) == (207)));
    let cref_ref: *mut u32 = (&raw const (*cr) as *mut u32);
    (*cref_ref) = 208_u32;
    assert!(((x) == (208)));
    let func_cast: *mut u32 = (&raw mut x as *mut u32);
    (*func_cast) = 202_u32;
    assert!(((x) == (202)));
    (*(&raw mut x as *mut u32)) = 203_u32;
    assert!(((x) == (203)));
    let roundtrip: *mut i32 = (&raw mut (*(&raw mut x as *mut u32)) as *mut i32);
    (*roundtrip) = 204;
    assert!(((x) == (204)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)) = 0;
    match (
        { 1_u32 },
        &mut (*(&raw mut (*((counted_ref_6(LvalueRef::bind(&mut a))).as_ptr() as *mut i32))
            as *mut u32)),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)) == (1)) && ((a) == (13)))
    );
    (*(&raw mut (*((counted_ref_6(LvalueRef::bind(&mut a))).as_ptr() as *mut i32)) as *mut u32))
        .prefix_inc();
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)) == (2)) && ((a) == (14)))
    );
    &((*(&raw mut (*counted_arr_7(&mut arr)) as *mut [u32; 2]))[(1) as usize]);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_count_5)) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct WithMatrix {
    pub m: [[i32; 2]; 2],
}
pub static mut matrix_9: std::cell::LazyCell<[[i32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[1, 2], [3, 4]] });
pub unsafe fn sum_matrix_10(m: *const [[u32; 2]; 2]) -> u32 {
    return ((((*m)[(0) as usize][(0) as usize]).wrapping_add((*m)[(0) as usize][(1) as usize]))
        .wrapping_add((*m)[(1) as usize][(0) as usize]))
    .wrapping_add((*m)[(1) as usize][(1) as usize]);
}
pub unsafe fn matrix_at_11(m: *mut [[i32; 2]; 2], mut i: i32, mut j: i32) -> u32 {
    return (*(&raw mut (*m) as *mut [[u32; 2]; 2]))[(i) as usize][(j) as usize];
}
pub unsafe fn test_arrays_of_arrays_12() {
    let mut m: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    let u: *mut [[u32; 2]; 2] = (&raw mut m as *mut [[u32; 2]; 2]);
    (*u)[(1) as usize][(0) as usize] = 9_u32;
    (*u)[(0) as usize][(1) as usize] = ((*u)[(0) as usize][(1) as usize]).wrapping_add(5_u32);
    (*u)[(1) as usize][(1) as usize].prefix_inc();
    assert!(
        ((((m[(1) as usize][(0) as usize]) == (9)) && ((m[(0) as usize][(1) as usize]) == (7)))
            && ((m[(1) as usize][(1) as usize]) == (5)))
    );
    assert!(
        (((sum_matrix_10(u,)) == (22_u32))
            && ((sum_matrix_10((&raw mut m as *mut [[u32; 2]; 2]),)) == (22_u32)))
    );
    assert!(((matrix_at_11(&mut m, 1, 1,)) == (5_u32)));
    {
        let mut __begin1: *mut [u32; 2] = (*u).as_mut_ptr();
        let mut __end1: *mut [u32; 2] = (*u).as_mut_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let row: *mut [u32; 2] = &mut (*__begin1);
            {
                let mut __begin2: *mut u32 = (*row).as_mut_ptr();
                let mut __end2: *mut u32 = (*row).as_mut_ptr().offset((2_i64) as isize);
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e: *mut u32 = &mut (*__begin2);
                    (*e) = (*e).wrapping_add(1_u32);
                }
            }
        }
    }
    assert!((((m[(0) as usize][(0) as usize]) == (2)) && ((m[(1) as usize][(1) as usize]) == (6))));
    let mut flat: *mut u32 = (m[(1) as usize].as_mut_ptr() as *mut u32);
    assert!(((*flat.offset((0) as isize)) == (10_u32)));
    let mut s: WithMatrix = WithMatrix {
        m: [[1, 2], [3, 4]],
    };
    (*(&raw mut s.m as *mut [[u32; 2]; 2]))[(1) as usize][(0) as usize] = 7_u32;
    assert!(((s.m[(1) as usize][(0) as usize]) == (7)));
    assert!((((*(&raw mut s.m as *mut [u32; 4]))[(2) as usize]) == (7_u32)));
    assert!(((*(&raw mut s.m[(1) as usize] as *mut u32)) == (7_u32)));
    (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut matrix_9))
        as *mut [[u32; 2]; 2]))[(1) as usize][(1) as usize] = 8_u32;
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut matrix_9))[(1) as usize][(1) as usize])
            == (8))
    );
    let mut line: [i32; 4] = [1, 2, 3, 4];
    let w: *mut [[u16; 2]; 4] = (&raw mut line as *mut [[u16; 2]; 4]);
    assert!(
        ((((*w)[(2) as usize][(0) as usize] as i32) == (3))
            && (((*w)[(2) as usize][(1) as usize] as i32) == (0)))
    );
    (*w)[(2) as usize][(1) as usize] = 1_u16;
    assert!(((line[(2) as usize]) == (65539)));
    let same: *mut [[i32; 2]; 2] = (&raw mut line as *mut [[i32; 2]; 2]);
    (*same)[(1) as usize][(1) as usize] = 40;
    assert!(((line[(3) as usize]) == (40)));
    assert!(((*(&raw mut m as *mut u32)) == (2_u32)));
    (*(&raw mut m as *mut u32)) = 3_u32;
    assert!(((m[(0) as usize][(0) as usize]) == (3)));
}
pub unsafe fn add_one_13(mut x: i32) -> i32 {
    return ((x) + (1));
}
pub unsafe fn test_function_references_14() {
    let g: Option<unsafe fn()> = std::mem::transmute::<
        Option<unsafe fn(i32) -> i32>,
        Option<unsafe fn()>,
    >(Some(add_one_13 as unsafe fn(i32) -> i32));
    let h: Option<unsafe fn(i32) -> i32> =
        std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(g);
    assert!((((h).unwrap()(1,)) == (2)));
    assert!(
        (((std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(g)).unwrap()(
            2,
        )) == (3))
    );
    let mut p: Option<unsafe fn()> = std::mem::transmute::<
        Option<unsafe fn(i32) -> i32>,
        Option<unsafe fn()>,
    >(Some(add_one_13 as unsafe fn(i32) -> i32));
    assert!(
        (((std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(p)).unwrap()(
            3,
        )) == (4))
    );
    let mut q: Option<unsafe fn(i32) -> i32> =
        (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(g));
    assert!(((((q).unwrap()(4,)) == (5)) && ((q) == (Some(add_one_13 as unsafe fn(i32) -> i32)))));
}
pub unsafe fn test_parentheses_and_pointers_15() {
    let mut a: [i32; 2] = [1, 2];
    let r: *mut [u32; 2] = (&raw mut (a) as *mut [u32; 2]);
    assert!((((*r)[(1) as usize]) == (2_u32)));
    assert!((((*(&raw mut a as *mut [u32; 2]))[(1) as usize]) == (2_u32)));
    assert!(((*(a.as_mut_ptr() as *mut u32).offset((1) as isize)) == (2_u32)));
    let mut whole: *mut [u32; 2] = (&raw mut a as *mut [u32; 2]);
    (*whole)[(1) as usize] = 12_u32;
    assert!(((a[(1) as usize]) == (12)));
    assert!(
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut lit_16)))[(2) as usize] as i32)
            == (('c' as libc::c_char) as i32))
    );
}
static mut lit_16: std::cell::LazyCell<*const [u8; 4]> = std::cell::LazyCell::new(|| unsafe {
    (c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [u8; 4])
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut value: u32 = 67305985_u32;
    let mut bytes: *mut u8 = ((&mut value as *mut u32) as *mut u8);
    assert!((((*bytes.offset((0) as isize)) as i32) == (1)));
    assert!((((*bytes.offset((1) as isize)) as i32) == (2)));
    assert!((((*bytes.offset((2) as isize)) as i32) == (3)));
    assert!((((*bytes.offset((3) as isize)) as i32) == (4)));
    let mut arr: [u8; 4] = [1_u8, 2_u8, 3_u8, 4_u8];
    let mut arr16: *mut u16 = (arr.as_mut_ptr() as *mut u16);
    assert!((((*arr16.offset((0) as isize)) as i32) == (513)));
    assert!((((*arr16.offset((1) as isize)) as i32) == (1027)));
    test_reference_casts_8();
    test_arrays_of_arrays_12();
    test_function_references_14();
    test_parentheses_and_pointers_15();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const side_count_5);
    std::cell::LazyCell::force(&*&raw const matrix_9);
}
