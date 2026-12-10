extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_2_zero_initialized_padding_Padded {
    #[offset(0)]
    pub letter: i8,
    #[offset(4)]
    pub number: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_2_zero_initialized_padding_TailPadded {
    #[offset(0)]
    pub number: i32,
    #[offset(4)]
    pub letter: i8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct p6_2_zero_initialized_padding_HoldsPadded {
    #[offset(0)]
    pub letter: i8,
    #[offset(4)]
    #[byte_size(8)]
    pub inner: p6_2_zero_initialized_padding_Padded,
    #[offset(12)]
    pub small: i16,
}
thread_local!(
    pub static static_padded_0: Value<p6_2_zero_initialized_padding_Padded> = {
        let __static: Value<p6_2_zero_initialized_padding_Padded> = Rc::new(RefCell::new(
            <p6_2_zero_initialized_padding_Padded>::default(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_padded_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_tail_padded_1: Value<p6_2_zero_initialized_padding_TailPadded> = {
        let __static: Value<p6_2_zero_initialized_padding_TailPadded> = Rc::new(RefCell::new(
            <p6_2_zero_initialized_padding_TailPadded>::default(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_tail_padded_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_holds_padded_2: Value<p6_2_zero_initialized_padding_HoldsPadded> = {
        let __static: Value<p6_2_zero_initialized_padding_HoldsPadded> = Rc::new(RefCell::new(
            <p6_2_zero_initialized_padding_HoldsPadded>::default(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_holds_padded_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_padded_array_3: Value<Box<[p6_2_zero_initialized_padding_Padded]>> = {
        let __static: Value<Box<[p6_2_zero_initialized_padding_Padded]>> = Rc::new(RefCell::new(
            (0..2)
                .map(|_| <p6_2_zero_initialized_padding_Padded>::default())
                .collect::<Box<[p6_2_zero_initialized_padding_Padded]>>(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_padded_array_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn check_zero_bytes_4(mut bytes: Ptr<u8>, mut size: u64) {
    {
        let mut i: u64 = 0_u64;
        'loop_: while (i < size) {
            'for_body: {
                assert!((((elem!(bytes, i).read()) as i32) == 0));
            }
            i.prefix_inc();
        }
    }
}
pub fn test_5() {
    ({
        check_zero_bytes_4(
            (static_padded_0.with(|v| v.as_pointer())).reinterpret_cast::<u8>(),
            (8usize as u64),
        )
    });
    ({
        check_zero_bytes_4(
            (static_tail_padded_1.with(|v| v.as_pointer())).reinterpret_cast::<u8>(),
            (8usize as u64),
        )
    });
    ({
        check_zero_bytes_4(
            (static_holds_padded_2.with(|v| v.as_pointer())).reinterpret_cast::<u8>(),
            (16usize as u64),
        )
    });
    ({
        check_zero_bytes_4(
            (static_padded_array_3.with(|v| v.as_pointer())).reinterpret_cast::<u8>(),
            (16usize as u64),
        )
    });
    let value_padded: Value<p6_2_zero_initialized_padding_Padded> = Rc::new(RefCell::new(
        <p6_2_zero_initialized_padding_Padded>::default(),
    ));
    ({
        check_zero_bytes_4(
            (value_padded.as_pointer()).reinterpret_cast::<u8>(),
            (8usize as u64),
        )
    });
    let value_holds_padded: Value<p6_2_zero_initialized_padding_HoldsPadded> = Rc::new(
        RefCell::new(<p6_2_zero_initialized_padding_HoldsPadded>::default()),
    );
    ({
        check_zero_bytes_4(
            (value_holds_padded.as_pointer()).reinterpret_cast::<u8>(),
            (16usize as u64),
        )
    });
    let mut heap_padded: Ptr<p6_2_zero_initialized_padding_Padded> =
        Ptr::alloc(<p6_2_zero_initialized_padding_Padded>::default());
    ({ check_zero_bytes_4(heap_padded.reinterpret_cast::<u8>(), (8usize as u64)) });
    heap_padded.delete();
    let mut heap_tail_padded: Ptr<p6_2_zero_initialized_padding_TailPadded> =
        Ptr::alloc(<p6_2_zero_initialized_padding_TailPadded>::default());
    ({ check_zero_bytes_4(heap_tail_padded.reinterpret_cast::<u8>(), (8usize as u64)) });
    heap_tail_padded.delete();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = static_padded_0.with(|_| ());
    let _ = static_tail_padded_1.with(|_| ());
    let _ = static_holds_padded_2.with(|_| ());
    let _ = static_padded_array_3.with(|_| ());
}
