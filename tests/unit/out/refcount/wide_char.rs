extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn get_0(mut s: Ptr<i8>) -> Ptr<i8> {
    return (s).clone();
}
pub fn get_1(mut s: Ptr<i32>) -> Ptr<i32> {
    return (s).clone();
}
pub fn get_2(mut s: Ptr<u8>) -> Ptr<u8> {
    return (s).clone();
}
pub fn get_3(mut s: Ptr<u16>) -> Ptr<u16> {
    return (s).clone();
}
pub fn get_4(mut s: Ptr<u32>) -> Ptr<u32> {
    return (s).clone();
}
pub fn second_5(s: LvalueRef<Const<Box<[i8]>>>) -> i8 {
    let s = s.as_pointer();
    return (elem!(s.decay(), 1).read());
}
pub fn second_6(s: LvalueRef<Const<Box<[i32]>>>) -> i32 {
    let s = s.as_pointer();
    return (elem!(s.decay(), 1).read());
}
pub fn second_7(s: LvalueRef<Const<Box<[u8]>>>) -> u8 {
    let s = s.as_pointer();
    return (elem!(s.decay(), 1).read());
}
pub fn second_8(s: LvalueRef<Const<Box<[u16]>>>) -> u16 {
    let s = s.as_pointer();
    return (elem!(s.decay(), 1).read());
}
pub fn second_9(s: LvalueRef<Const<Box<[u32]>>>) -> u32 {
    let s = s.as_pointer();
    return (elem!(s.decay(), 1).read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c: Ptr<i8> = Ptr::<i8>::from_string_literal(b"A").cast_mut().decay();
    let mut w: Ptr<i32> = Ptr::<i32>::from_string_literal(&[65 as i32, 258 as i32, 0 as i32])
        .cast_mut()
        .decay();
    let mut b: Ptr<u8> = Ptr::<u8>::from_string_literal(&[196 as u8, 130 as u8, 0 as u8])
        .cast_mut()
        .decay();
    let mut s: Ptr<u16> = Ptr::<u16>::from_string_literal(&[65 as u16, 258 as u16, 0 as u16])
        .cast_mut()
        .decay();
    let mut l: Ptr<u32> = Ptr::<u32>::from_string_literal(&[65 as u32, 258 as u32, 0 as u32])
        .cast_mut()
        .decay();
    assert!((((elem!(c, 0).read()) as i32) == (('A' as i8) as i32)));
    assert!((((elem!(b, 0).read()) as i32) == 196) && (((elem!(b, 1).read()) as i32) == 130));
    assert!(((elem!(w, 1).read()) == 258));
    assert!((((elem!(s, 1).read()) as i32) == 258));
    assert!(((elem!(l, 1).read()) == 258_u32));
    assert!(
        (((elem!(w, 2).read()) == 0) && (((elem!(s, 2).read()) as i32) == 0))
            && ((elem!(l, 2).read()) == 0_u32)
    );
    assert!(
        (((elem!(
            ({ get_0(Ptr::<i8>::from_string_literal(b"A").cast_mut().decay(),) }),
            0
        )
        .read()) as i32)
            == (('A' as i8) as i32))
    );
    assert!(
        ((elem!(
            ({
                get_1(
                    Ptr::<i32>::from_string_literal(&[258 as i32, 0 as i32])
                        .cast_mut()
                        .decay(),
                )
            }),
            0
        )
        .read())
            == 258)
    );
    assert!(
        (((elem!(
            ({
                get_2(
                    Ptr::<u8>::from_string_literal(&[196 as u8, 130 as u8, 0 as u8])
                        .cast_mut()
                        .decay(),
                )
            }),
            0
        )
        .read()) as i32)
            == 196)
    );
    assert!(
        (((elem!(
            ({
                get_3(
                    Ptr::<u16>::from_string_literal(&[258 as u16, 0 as u16])
                        .cast_mut()
                        .decay(),
                )
            }),
            0
        )
        .read()) as i32)
            == 258)
    );
    assert!(
        ((elem!(
            ({
                get_4(
                    Ptr::<u32>::from_string_literal(&[258 as u32, 0 as u32])
                        .cast_mut()
                        .decay(),
                )
            }),
            0
        )
        .read())
            == 258_u32)
    );
    assert!(
        ((({
            second_5(LvalueRef::bind(
                Ptr::<i8>::from_string_literal(b"AB").cast_mut(),
            ))
        }) as i32)
            == (('B' as i8) as i32))
    );
    assert!(
        (({
            second_6(LvalueRef::bind(
                Ptr::<i32>::from_string_literal(&[65 as i32, 258 as i32, 0 as i32]).cast_mut(),
            ))
        }) == 258)
    );
    assert!(
        ((({
            second_7(LvalueRef::bind(
                Ptr::<u8>::from_string_literal(&[196 as u8, 130 as u8, 0 as u8]).cast_mut(),
            ))
        }) as i32)
            == 130)
    );
    assert!(
        ((({
            second_8(LvalueRef::bind(
                Ptr::<u16>::from_string_literal(&[65 as u16, 258 as u16, 0 as u16]).cast_mut(),
            ))
        }) as i32)
            == 258)
    );
    assert!(
        (({
            second_9(LvalueRef::bind(
                Ptr::<u32>::from_string_literal(&[65 as u32, 258 as u32, 0 as u32]).cast_mut(),
            ))
        }) == 258_u32)
    );
    let mut nw: usize = ((::std::mem::size_of::<[i32; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize)) as usize)
        .wrapping_sub(1_usize);
    let mut nb: usize = ((::std::mem::size_of::<[u8; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<u8>() as usize)) as usize)
        .wrapping_sub(1_usize);
    let mut ns: usize = ((::std::mem::size_of::<[u16; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<u16>() as usize)) as usize)
        .wrapping_sub(1_usize);
    let mut nl: usize = ((::std::mem::size_of::<[u32; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize)) as usize)
        .wrapping_sub(1_usize);
    assert!((((nw == 3_usize) && (nb == 3_usize)) && (ns == 3_usize)) && (nl == 3_usize));
    let mut pw: [i32; 4] = [258 as i32, 0 as i32, 0 as i32, 0 as i32];
    let mut ps: [u16; 4] = [258 as u16, 0 as u16, 0 as u16, 0 as u16];
    assert!(((pw[(0) as usize] == 258) && (pw[(1) as usize] == 0)) && (pw[(3) as usize] == 0));
    assert!(
        (((ps[(0) as usize] as i32) == 258) && ((ps[(1) as usize] as i32) == 0))
            && ((ps[(3) as usize] as i32) == 0)
    );
    let mut ew: [i32; 2] = [0 as i32, 0 as i32];
    assert!((ew[(0) as usize] == 0) && (ew[(1) as usize] == 0));
    let mut wc: i32 = (258 as i32);
    let mut bc: u8 = (65 as u8);
    let mut sc: u16 = (258 as u16);
    let mut lc: u32 = (258 as u32);
    assert!((((wc == 258) && ((bc as i32) == 65)) && ((sc as i32) == 258)) && (lc == 258_u32));
    assert!(
        (((::std::mem::size_of::<i32>() == ::std::mem::size_of::<i32>())
            && (::std::mem::size_of::<u8>() == 1_usize))
            && (::std::mem::size_of::<u16>() == 2_usize))
            && (::std::mem::size_of::<u32>() == 4_usize)
    );
    assert!(
        (((elem!(w, 1).read()) == (258 as i32))
            && (((elem!(s, 1).read()) as i32) == ((258 as u16) as i32)))
            && ((elem!(l, 1).read()) == (258 as u32))
    );
    assert!(
        (((elem!(b, 0).read()) as i32) == ((196 as u8) as i32))
            && (((elem!(b, 1).read()) as i32) == ((130 as u8) as i32))
    );
    assert!(
        (({
            second_6(LvalueRef::bind(
                Ptr::<i32>::from_string_literal(&[65 as i32, 258 as i32, 0 as i32]).cast_mut(),
            ))
        }) == (258 as i32))
            && ((({
                second_8(LvalueRef::bind(
                    Ptr::<u16>::from_string_literal(&[65 as u16, 258 as u16, 0 as u16]).cast_mut(),
                ))
            }) as i32)
                == ((258 as u16) as i32))
    );
    assert!(
        ((elem!(
            ({
                get_4(
                    Ptr::<u32>::from_string_literal(&[258 as u32, 0 as u32])
                        .cast_mut()
                        .decay(),
                )
            }),
            0
        )
        .read())
            == (258 as u32))
            && ((elem!(
                ({
                    get_4(
                        Ptr::<u32>::from_string_literal(&[258 as u32, 0 as u32])
                            .cast_mut()
                            .decay(),
                    )
                }),
                1
            )
            .read())
                == (0 as u32))
    );
    assert!((((10 as i32) == 10) && (((9 as u16) as i32) == 9)) && ((92 as u32) == 92_u32));
    assert!((((97 as i32) + 1) == (98 as i32)));
    assert!(((122 as u32).wrapping_sub((97 as u32)) == 25_u32));
    let mut wa: [i32; 3] = [(65 as i32), (258 as i32), (0 as i32)];
    assert!(((wa[(0) as usize] == 65) && (wa[(1) as usize] == 258)) && (wa[(2) as usize] == 0));
    wa[(0) as usize] = (66 as i32);
    assert!((wa[(0) as usize] == (('B' as i8) as i32)));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
