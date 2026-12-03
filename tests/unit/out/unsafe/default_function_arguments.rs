extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub unsafe fn baz_1(mut a: *mut i32, mut b: *mut i32) -> bool {
    return ((a) == (b));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Bar {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Bar {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Bar> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Bar {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Bar> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Bar {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Bar> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<()> for Bar {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(this, (1,));
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Bar = <Bar>::zero_init();
                <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
                __v
            }
        }
    }
}
pub static mut counter_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn next_3() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)).prefix_inc());
}
pub unsafe fn lazy_4(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn by_ref_5(b: *const Bar) -> i32 {
    return (*b).v;
}
pub static mut global_bar_6: std::cell::LazyCell<Bar> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Bar = <Bar>::zero_init();
        <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (9,));
        __v
    }
});
pub unsafe fn by_global_ref_7(b: *const Bar) -> i32 {
    return (*b).v;
}
pub unsafe fn shifted_8(mut x: i32, mut y: i32) -> i32 {
    return ((x) + (y));
}
pub unsafe fn first_9(r: *mut [i32; 3]) -> i32 {
    return (*r)[(0) as usize];
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Holder_int_ {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Holder_int_ {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Holder_int_ {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Holder_int_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Holder_int_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Holder_int_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((unsafe { foo_0(1, 10,) }) == (11)));
    assert!(((unsafe { foo_0(1, 2,) }) == (3)));
    let mut a: i32 = 0;
    assert!(
        (((unsafe { baz_1((&mut a as *mut i32), std::ptr::null_mut(),) }) as i32)
            == (false as i32))
    );
    assert!(
        (((unsafe {
            let _a: *mut i32 = (&mut a as *mut i32);
            let _b: *mut i32 = (&mut a as *mut i32);
            baz_1(_a, _b)
        }) as i32)
            == (true as i32))
    );
    object_unsafe!(b, Bar, (i32,), (1,));
    assert!(((b.v) == (1)));
    {
        let mut __tmp_0: Bar = <Bar>::zero_init();
        assert!(
            (((*{
                <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_0, (2,));
                &mut __tmp_0
            })
            .v) == (2))
        )
    };
    let mut arr: [Bar; 3] = [
        {
            let mut __v: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        {
            let mut __v: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        {
            let mut __v: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
    ];
    assert!(((arr[(0) as usize].v) == (1)));
    assert!(((arr[(2) as usize].v) == (1)));
    assert!(((unsafe { lazy_4(5,) }) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (0)));
    assert!(((unsafe { lazy_4((unsafe { next_3() }),) }) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (1)));
    assert!(
        ((unsafe {
            let mut _b: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _b, (7,));
            by_ref_5(&mut _b)
        }) == (7))
    );
    assert!(
        ((unsafe {
            let mut _b: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _b, (3,));
            by_ref_5(&mut _b)
        }) == (3))
    );
    assert!(
        ((unsafe {
            by_global_ref_7(&(*std::cell::LazyCell::force_mut(&mut *&raw mut global_bar_6)))
        }) == (9))
    );
    assert!(
        ((unsafe {
            let mut _b: Bar = <Bar>::zero_init();
            <Bar as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _b, (4,));
            by_global_ref_7(&mut _b)
        }) == (4))
    );
    object_unsafe!(h, Holder_int_, (i32,), (4,));
    assert!(((h.v) == (4)));
    assert!(((unsafe { shifted_8(3, -1_i32,) }) == (2)));
    assert!(((unsafe { shifted_8(3, 4,) }) == (7)));
    assert!(
        ((unsafe {
            let mut _r: [i32; 3] = [4, 5, 6];
            first_9(&mut _r)
        }) == (4))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_2);
    std::cell::LazyCell::force(&*&raw const global_bar_6);
}
