extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut g_byte_dtors_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut g_byte_sum_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Byte {
    pub v: u8,
}
impl DefaultConstructibleUnsafe for Byte {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).v).write(7_u8);
    }
}
impl DestructibleUnsafe for Byte {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_dtors_0)).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_sum_1)) += ((*this).v as i32);
    }
}
pub static mut g_next_id_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut g_log_3: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut g_log_len_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Small {
    pub id: i32,
}
impl DefaultConstructibleUnsafe for Small {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).id)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut g_next_id_2)).postfix_inc());
    }
}
impl DestructibleUnsafe for Small {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)).postfix_inc())
                as usize] = (*this).id;
    }
}
pub static mut g_empty_ctors_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut g_empty_dtors_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Empty {}
impl DefaultConstructibleUnsafe for Empty {
    unsafe fn default_constructor(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_ctors_5)).prefix_inc();
    }
}
impl DestructibleUnsafe for Empty {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_dtors_6)).prefix_inc();
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct WithVec {
    pub items: Vec<i32>,
}
impl WithVec {
    pub unsafe fn first(this: *const Self) -> i32 {
        return (&(*this)).items[(0_usize)];
    }
}
impl DefaultConstructibleUnsafe for WithVec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write(Vec::new());
        {
            let mut __tmp_0: i32 = 42;
            (*this).items.push_moved(&mut __tmp_0)
        };
    }
}
impl Default for WithVec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WithVec = <WithVec>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn check_and_delete_7(mut p: *mut i32) -> bool {
    let mut ok: bool = !((p).is_null());
    {
        let __p = p;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return ok;
}
pub unsafe fn get_u_after_delete_8(
    u: *mut Option<Box<[i32]>>,
    mut raw_: *mut i32,
) -> *mut Option<Box<[i32]>> {
    {
        let __p = raw_;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return u;
}
pub unsafe fn size_from_delete_9(mut p: *mut i32) -> i32 {
    let mut n: i32 = (*p.offset((0) as isize));
    {
        let __p = p;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut b1: *mut Byte =
        libcc2rs::alloc_array_unsafe::<Byte>(1_usize, || <Byte>::default_constructed());
    {
        let __p = b1;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_dtors_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_sum_1)) == (7)));
    let mut b3: *mut Byte =
        libcc2rs::alloc_array_unsafe::<Byte>(3_usize, || <Byte>::default_constructed());
    {
        let __p = b3;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_dtors_0)) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_byte_sum_1)) == (28)));
    let mut z1: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(0_usize, || 0_i32);
    let mut z2: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(0_usize, || 0_i32);
    assert!(((!((z1).is_null())) && (!((z2).is_null()))) && ((z1) != (z2)));
    {
        let __p = z1;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    {
        let __p = z2;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut zs: *mut Small =
        libcc2rs::alloc_array_unsafe::<Small>(0_usize, || <Small>::default_constructed());
    assert!(!((zs).is_null()));
    {
        let __p = zs;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_next_id_2)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (0))
    );
    let mut np: *mut Small = std::ptr::null_mut();
    {
        let __p = np;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (0)));
    let mut s1: *mut Small =
        libcc2rs::alloc_array_unsafe::<Small>(1_usize, || <Small>::default_constructed());
    {
        let __p = s1;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut s3: *mut Small =
        libcc2rs::alloc_array_unsafe::<Small>(3_usize, || <Small>::default_constructed());
    {
        let __p = s3;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (4)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(0) as usize]) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(1) as usize]) == (4)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(2) as usize]) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(3) as usize]) == (2))
    );
    let mut e0: *mut Empty =
        libcc2rs::alloc_array_unsafe::<Empty>(0_usize, || <Empty>::default_constructed());
    {
        let __p = e0;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_ctors_5)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_dtors_6)) == (0))
    );
    let mut e4: *mut Empty =
        libcc2rs::alloc_array_unsafe::<Empty>(4_usize, || <Empty>::default_constructed());
    {
        let __p = e4;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_ctors_5)) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_empty_dtors_6)) == (4))
    );
    let mut cs: *const Small =
        (libcc2rs::alloc_array_unsafe::<Small>(2_usize, || <Small>::default_constructed()))
            .cast_const();
    {
        let __p = cs;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p.cast_mut())).rev() {
                DestructibleUnsafe::destroy(__p.cast_mut().add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p.cast_mut());
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (6))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(4) as usize]) == (6)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(5) as usize]) == (5))
    );
    let mut a2d: *mut [Small; 2] = libcc2rs::alloc_array_unsafe::<[Small; 2]>(2_usize, || {
        std::array::from_fn::<_, 2, _>(|_| <Small>::default_constructed())
    });
    {
        let __p = a2d;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (10))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(6) as usize])
                == (10)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(7) as usize]) == (9)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(8) as usize]) == (8)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(9) as usize]) == (7))
    );
    let mut wv: *mut WithVec =
        libcc2rs::alloc_array_unsafe::<WithVec>(2_usize, || <WithVec>::default());
    assert!(
        ((unsafe { WithVec::first(&raw const (*wv.offset((0) as isize)),) }) == (42))
            && ((unsafe { WithVec::first(&raw const (*wv.offset((1) as isize)),) }) == (42))
    );
    {
        let __p = wv;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut ap: *mut i32 = std::ptr::null_mut();
    ap = libcc2rs::alloc_array_unsafe::<i32>(3_usize, || 0_i32);
    (*ap.offset((2) as isize)) = 9;
    assert!(((*ap.offset((2) as isize)) == (9)));
    {
        let __p = ap;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    {
        let __p =
            (libcc2rs::alloc_array_unsafe::<Small>(1_usize, || <Small>::default_constructed()));
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_len_4)) == (11))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut g_log_3))[(10) as usize]) == (11))
    );
    let mut ci: *mut i32 = libcc2rs::alloc_array_from_unsafe::<i32, _>([10, 20, 0_i32, 0_i32]);
    assert!(
        ((((*ci.offset((0) as isize)) == (10)) && ((*ci.offset((1) as isize)) == (20)))
            && ((*ci.offset((2) as isize)) == (0)))
            && ((*ci.offset((3) as isize)) == (0))
    );
    {
        let __p = ci;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut cond: bool = true;
    let mut u1: Option<Box<[i32]>> = Some(Box::from_raw(if cond {
        Box::leak((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    } else {
        Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    }));
    (*u1.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(1_usize)) = 17;
    assert!(
        ((*u1
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(1_usize))
            == (17))
    );
    u1 = Some(Box::from_raw(if !(cond) {
        Box::leak((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    } else {
        Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
    }));
    (*u1.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 29;
    assert!(
        ((*u1
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (29))
    );
    let mut u2: Option<Box<[i32]>> = Some(Box::from_raw(
        if (unsafe { check_and_delete_7(libcc2rs::alloc_array_unsafe::<i32>(1_usize, || 0_i32)) }) {
            Box::leak((0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        } else {
            Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        },
    ));
    (*u2.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(0_usize)) = 31;
    assert!(
        ((*u2
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (31))
    );
    let mut u3: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u3.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(1_usize)) = 41;
    assert!(
        ((*u3
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(1_usize))
            == (41))
    );
    let mut u4: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u4.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(0_usize)) = 53;
    assert!(
        ((*u4
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (53))
    );
    let mut u5: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([11, 22]))));
    assert!(
        ((*u5
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (11))
            && ((*u5
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (22))
    );
    let mut u6: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([3, 4]))));
    assert!(
        ((*u6
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (3))
            && ((*u6
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (4))
    );
    u6 = Some(Box::from_raw(Box::leak(Box::new([7, 8]))));
    assert!(
        ((*u6
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (7))
            && ((*u6
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (8))
    );
    let mut u7: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([5, 6]))));
    assert!(
        ((*u7
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (5))
            && ((*u7
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (6))
    );
    let mut u8: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u8.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 61;
    assert!(
        ((*u8
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (61))
    );
    u8 = Some(Box::from_raw(Box::leak(Box::new([62, 63]))));
    assert!(
        ((*u8
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (62))
            && ((*u8
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (63))
    );
    let mut u9: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u9.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(1_usize)) = 71;
    assert!(
        ((*u9
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(1_usize))
            == (71))
    );
    u9 = Some(Box::from_raw(Box::leak(
        (0..2_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u9.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(1_usize)) = 72;
    assert!(
        ((*u9
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(1_usize))
            == (72))
    );
    let mut u10: Option<Box<[i32]>> = Some(Box::from_raw({
        let mut tmp: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(1_usize, || 0_i32);
        (*tmp.offset((0) as isize)) = 3;
        let mut n: i32 = (*tmp.offset((0) as isize));
        {
            let __p = tmp;
            if !__p.is_null() {
                libcc2rs::dealloc_array_unsafe(__p);
            }
        };
        Box::leak((0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>())
    }));
    (*u10
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 81;
    assert!(
        ((*u10
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (81))
    );
    u10 = Some(Box::from_raw({
        let mut n: i32 = 4;
        Box::leak((0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>())
    }));
    (*u10
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(3_usize)) = 82;
    assert!(
        ((*u10
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(3_usize))
            == (82))
    );
    (*(unsafe {
        get_u_after_delete_8(
            &mut u10,
            libcc2rs::alloc_array_unsafe::<i32>(1_usize, || 0_i32),
        )
    })) = Some(Box::from_raw(Box::leak(Box::new([91, 92, 93]))));
    assert!(
        ((*u10
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (91))
            && ((*u10
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(2_usize))
                == (93))
    );
    let mut u11: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..((unsafe { size_from_delete_9(libcc2rs::alloc_array_from_unsafe::<i32, _>([3])) })
            as usize))
            .map(|_| 0_i32)
            .collect::<Box<[i32]>>(),
    )));
    (*u11
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 99;
    assert!(
        ((*u11
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (99))
    );
    let mut vec_u: Vec<Option<Box<[i32]>>> = Vec::new();
    vec_u.push_mut(Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ))));
    (*vec_u[(0_usize)]
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 101;
    assert!(
        ((*vec_u[(0_usize)]
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (101))
    );
    let mut deq_u: Vec<Option<Box<[i32]>>> = Vec::new();
    deq_u.push_mut(Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ))));
    (*deq_u[0]
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 102;
    assert!(
        ((*deq_u[0]
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (102))
    );
    let mut pair_u: (i32, Option<Box<[i32]>>) = (
        1,
        Some(Box::from_raw(Box::leak(
            (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
        ))),
    );
    (*pair_u
        .1
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 103;
    assert!(
        ((*pair_u
            .1
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (103))
    );
    let mut u12: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u12
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 104;
    assert!(
        ((*u12
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (104))
    );
    u12 = Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u12
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 105;
    assert!(
        ((*u12
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (105))
    );
    let mut u13: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u13
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(1_usize)) = 106;
    assert!(
        ((*u13
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(1_usize))
            == (106))
    );
    let mut u14: Option<Box<[i32]>> = Some(Box::from_raw(if cond {
        Box::leak(Box::new([107, 108]))
    } else {
        Box::leak(Box::new([109, 110]))
    }));
    assert!(
        ((*u14
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (107))
            && ((*u14
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (108))
    );
    let mut u15: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([111, 112]))));
    assert!(
        ((*u15
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (111))
            && ((*u15
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (112))
    );
    let mut u16: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([113, 114]))));
    assert!(
        ((*u16
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (113))
            && ((*u16
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (114))
    );
    let mut u17: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(Box::new([115, 116]))));
    assert!(
        ((*u17
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(0_usize))
            == (115))
            && ((*u17
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(1_usize))
                == (116))
    );
    let mut u18: Option<Box<[i32]>> = Some(Box::from_raw(Box::leak(
        (0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>(),
    )));
    (*u18
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(2_usize)) = 117;
    assert!(
        ((*u18
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(2_usize))
            == (117))
    );
    let mut u19: Option<Box<[*mut i32]>> = Some(Box::from_raw(Box::leak(Box::new([
        libcc2rs::alloc_array_from_unsafe::<i32, _>([1, 2, 3]),
        libcc2rs::alloc_array_from_unsafe::<i32, _>([4, 5]),
    ]))));
    assert!(
        ((*(*u19
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
            .add(0_usize))
        .offset((2) as isize))
            == (3))
            && ((*(*u19
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
                .add(1_usize))
            .offset((1) as isize))
                == (5))
    );
    {
        let __p = (*u19
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
            .add(0_usize));
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    {
        let __p = (*u19
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
            .add(1_usize));
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    (unsafe { libc::printf(c"ok\n".as_ptr() as *const libc::c_char) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_byte_dtors_0);
    std::cell::LazyCell::force(&*&raw const g_byte_sum_1);
    std::cell::LazyCell::force(&*&raw const g_next_id_2);
    std::cell::LazyCell::force(&*&raw const g_log_3);
    std::cell::LazyCell::force(&*&raw const g_log_len_4);
    std::cell::LazyCell::force(&*&raw const g_empty_ctors_5);
    std::cell::LazyCell::force(&*&raw const g_empty_dtors_6);
}
