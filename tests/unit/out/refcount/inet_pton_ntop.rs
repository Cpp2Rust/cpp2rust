extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_s6_addr_access_0() {
    let loopback: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        1_u8,
    ])));
    let addr: Value<libcc2rs::In6Addr> = Rc::new(RefCell::new(Default::default()));
    let mut ap: Ptr<libcc2rs::In6Addr> = (addr.as_pointer());
    {
        let mut __tmp_0 =
            { (anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer())).to_any() };
        __tmp_0.memcpy(&(loopback.decay()).to_any(), 16_usize);
        (__tmp_0).clone()
    };
    assert!(
        ((anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()))
            .to_any()
            .memcmp(&(loopback.decay()).to_any(), 16_usize)
            == 0)
    );
    elem!(
        anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
        0
    )
    .write(32_u8);
    elem!(
        anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()),
        1
    )
    .write(1_u8);
    assert!(
        ((((elem!(
            anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
            0
        )
        .read()) as i32)
            == 32)
            && (((elem!(
                anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()),
                1
            )
            .read()) as i32)
                == 1))
    );
    elem!(
        anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
        15
    )
    .write({
        (((elem!(
            anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
            15
        )
        .read()) as i32)
            + 4) as u8
    });
    elem!(
        anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()),
        15
    )
    .with_mut(|__v| __v.postfix_inc());
    assert!(
        (((elem!(
            anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
            15
        )
        .read()) as i32)
            == 6)
    );
    let mut bytes: Ptr<u8> = anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer());
    elem!(bytes, 2).write(7_u8);
    assert!(
        (((elem!(
            anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()),
            2
        )
        .read()) as i32)
            == 7)
    );
    let mut fourth: Ptr<u8> =
        (anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer()).offset((3) as isize));
    fourth.write(8_u8);
    assert!(
        (((elem!(
            anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()),
            3
        )
        .read()) as i32)
            == 8)
    );
    {
        let mut __tmp_1 =
            { (anon_1::__u6_addr8((In6Addr::s6_addr((ap).clone())).as_pointer())).to_any() };
        __tmp_1.memcpy(&(loopback.decay()).to_any(), 16_usize);
        (__tmp_1).clone()
    };
    assert!(
        ((anon_1::__u6_addr8((In6Addr::s6_addr(addr.as_pointer())).as_pointer()))
            .to_any()
            .memcmp(&(loopback.decay()).to_any(), 16_usize)
            == 0)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_s6_addr_access_0() });
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_u8).collect::<Box<[u8]>>()));
    assert!(
        ({
            let mut __tmp_2 = { (buf.decay()).to_any() };
            if libc::AF_INET == libc::AF_INET {
                match Ptr::<i8>::from_string_literal(b"1.2.3.4").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_2
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else if libc::AF_INET == libc::AF_INET6 {
                match Ptr::<i8>::from_string_literal(b"1.2.3.4").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_2
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else {
                libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                -1
            }
        } == 1)
    );
    assert!(
        ({
            ((((((*buf.borrow())[(0) as usize] as i32) == 1)
                && (((*buf.borrow())[(1) as usize] as i32) == 2))
                && (((*buf.borrow())[(2) as usize] as i32) == 3))
                && (((*buf.borrow())[(3) as usize] as i32) == 4))
        })
    );
    assert!(
        ({
            let mut __tmp_3 = { (buf.decay()).to_any() };
            if libc::AF_INET == libc::AF_INET {
                match Ptr::<i8>::from_string_literal(b"999.1.1.1").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_3
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else if libc::AF_INET == libc::AF_INET6 {
                match Ptr::<i8>::from_string_literal(b"999.1.1.1").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_3
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else {
                libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                -1
            }
        } == 0)
    );
    assert!(
        ({
            let mut __tmp_4 = { (buf.decay()).to_any() };
            if libc::AF_INET == libc::AF_INET {
                match Ptr::<i8>::from_string_literal(b"not an ip").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_4
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else if libc::AF_INET == libc::AF_INET6 {
                match Ptr::<i8>::from_string_literal(b"not an ip").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_4
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else {
                libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                -1
            }
        } == 0)
    );
    assert!(
        ({
            let mut __tmp_5 = { (buf.decay()).to_any() };
            if libc::AF_INET6 == libc::AF_INET {
                match Ptr::<i8>::from_string_literal(b"::1").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_5
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else if libc::AF_INET6 == libc::AF_INET6 {
                match Ptr::<i8>::from_string_literal(b"::1").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_5
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else {
                libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                -1
            }
        } == 1)
    );
    assert!(
        ({
            ((((*buf.borrow())[(0) as usize] as i32) == 0)
                && (((*buf.borrow())[(15) as usize] as i32) == 1))
        })
    );
    assert!(
        ({
            let mut __tmp_6 = { (buf.decay()).to_any() };
            if libc::AF_INET6 == libc::AF_INET {
                match Ptr::<i8>::from_string_literal(b"2001:db8::5").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_6
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else if libc::AF_INET6 == libc::AF_INET6 {
                match Ptr::<i8>::from_string_literal(b"2001:db8::5").with_c_bytes(|__s| {
                    str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                }) {
                    Some(__ip) => {
                        __tmp_6
                            .reinterpret_cast::<u8>()
                            .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                        1
                    }
                    None => 0,
                }
            } else {
                libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                -1
            }
        } == 1)
    );
    assert!(
        ({
            (((((*buf.borrow())[(0) as usize] as i32) == 32)
                && (((*buf.borrow())[(1) as usize] as i32) == 1))
                && (((*buf.borrow())[(15) as usize] as i32) == 5))
        })
    );
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let four: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([10_u8, 0_u8, 0_u8, 1_u8])));
    assert!(
        ({
            let mut __it1 = {
                let mut __tmp_7 = { (four.decay()).to_any() };
                let mut __tmp_8 = { text.decay() };
                let __text = if libc::AF_INET == libc::AF_INET {
                    let __b: [u8; 4] = __tmp_7
                        .reinterpret_cast::<u8>()
                        .with_slice(4, |__s| __s.try_into().unwrap());
                    Some(std::net::Ipv4Addr::from(__b).to_string())
                } else if libc::AF_INET == libc::AF_INET6 {
                    let __b: [u8; 16] = __tmp_7
                        .reinterpret_cast::<u8>()
                        .with_slice(16, |__s| __s.try_into().unwrap());
                    Some(std::net::Ipv6Addr::from(__b).to_string())
                } else {
                    None
                };
                match __text {
                    Some(__s)
                        if (__s.len() as u32)
                            < (::std::mem::size_of::<[i8; 64]>() as libc::socklen_t) =>
                    {
                        let __n = __s.len();
                        __tmp_8.write_c_bytes(__s.as_bytes());
                        elem!(__tmp_8, __n).write(0);
                        (__tmp_8).clone()
                    }
                    Some(_) => {
                        libcc2rs::cpp2rust_errno().write(::libc::ENOSPC);
                        Ptr::null()
                    }
                    None => {
                        libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                        Ptr::null()
                    }
                }
            }
            .to_c_string_iterator();
            let mut __it2 = Ptr::<i8>::from_string_literal(b"10.0.0.1").to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    let sixteen: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 16])));
    (*sixteen.borrow_mut())[(15) as usize] = 1_u8;
    assert!(
        ({
            let mut __it1 = {
                let mut __tmp_9 = { (sixteen.decay()).to_any() };
                let mut __tmp_10 = { text.decay() };
                let __text = if libc::AF_INET6 == libc::AF_INET {
                    let __b: [u8; 4] = __tmp_9
                        .reinterpret_cast::<u8>()
                        .with_slice(4, |__s| __s.try_into().unwrap());
                    Some(std::net::Ipv4Addr::from(__b).to_string())
                } else if libc::AF_INET6 == libc::AF_INET6 {
                    let __b: [u8; 16] = __tmp_9
                        .reinterpret_cast::<u8>()
                        .with_slice(16, |__s| __s.try_into().unwrap());
                    Some(std::net::Ipv6Addr::from(__b).to_string())
                } else {
                    None
                };
                match __text {
                    Some(__s)
                        if (__s.len() as u32)
                            < (::std::mem::size_of::<[i8; 64]>() as libc::socklen_t) =>
                    {
                        let __n = __s.len();
                        __tmp_10.write_c_bytes(__s.as_bytes());
                        elem!(__tmp_10, __n).write(0);
                        (__tmp_10).clone()
                    }
                    Some(_) => {
                        libcc2rs::cpp2rust_errno().write(::libc::ENOSPC);
                        Ptr::null()
                    }
                    None => {
                        libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                        Ptr::null()
                    }
                }
            }
            .to_c_string_iterator();
            let mut __it2 = Ptr::<i8>::from_string_literal(b"::1").to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    assert!(
        (({
            let mut __tmp_11 = { (four.decay()).to_any() };
            let mut __tmp_12 = { text.decay() };
            let __text = if libc::AF_INET == libc::AF_INET {
                let __b: [u8; 4] = __tmp_11
                    .reinterpret_cast::<u8>()
                    .with_slice(4, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv4Addr::from(__b).to_string())
            } else if libc::AF_INET == libc::AF_INET6 {
                let __b: [u8; 16] = __tmp_11
                    .reinterpret_cast::<u8>()
                    .with_slice(16, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv6Addr::from(__b).to_string())
            } else {
                None
            };
            match __text {
                Some(__s) if (__s.len() as u32) < (4 as libc::socklen_t) => {
                    let __n = __s.len();
                    __tmp_12.write_c_bytes(__s.as_bytes());
                    elem!(__tmp_12, __n).write(0);
                    (__tmp_12).clone()
                }
                Some(_) => {
                    libcc2rs::cpp2rust_errno().write(::libc::ENOSPC);
                    Ptr::null()
                }
                None => {
                    libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                    Ptr::null()
                }
            }
        })
        .is_null())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
