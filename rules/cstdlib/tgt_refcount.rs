// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(a0: AnyPtr) {
    libcc2rs::c_free(a0)
}

fn f3(a0: usize) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f4(a0: AnyPtr, a1: usize) -> AnyPtr {
    libcc2rs::c_realloc(a0, a1)
}

fn f5(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_calloc(a0, a1)
}

fn f6(a0: Ptr<i8>) -> Ptr<i8> {
    use ::std::os::unix::ffi::OsStrExt;
    match a0.with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name))) {
        Some(__val) => Ptr::alloc_c_str(__val.as_bytes()),
        None => Ptr::null(),
    }
}

fn f9(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0.with_c_os_str(|__path| ::std::fs::canonicalize(__path)) {
        Ok(__p) => {
            let mut __bytes = __p.into_os_string().into_encoded_bytes();
            __bytes.push(0);
            if a1.is_null() {
                Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
            } else {
                a1.write_c_bytes(&__bytes);
                a1
            }
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            Ptr::null()
        }
    }
}

fn f7(
    a0: AnyPtr,
    a1: AnyPtr,
    a2: usize,
    a3: usize,
    a4: FnPtr<fn(AnyPtr, AnyPtr) -> i32>,
) -> AnyPtr {
    let __base = a1.reinterpret_cast::<u8>();
    let mut __lo: isize = 0;
    let mut __hi: isize = a2 as isize - 1;
    let mut __found = AnyPtr::default();
    while __lo <= __hi && __found.is_null() {
        let __mid = __lo + (__hi - __lo) / 2;
        let __elem = __base.offset(__mid as usize * a3);
        let __r = a4.call(a0.clone(), __elem.to_any());
        if __r == 0 {
            __found = __elem.to_any();
        } else if __r < 0 {
            __hi = __mid - 1;
        } else {
            __lo = __mid + 1;
        }
    }
    __found
}

fn f8(a0: AnyPtr, a1: usize, a2: usize, a3: FnPtr<fn(AnyPtr, AnyPtr) -> i32>) {
    let __base = a0.reinterpret_cast::<u8>();
    for __i in 0..a1 {
        let mut __min = __i;
        for __j in (__i + 1)..a1 {
            if a3.call(
                __base.offset(__j * a2).to_any(),
                __base.offset(__min * a2).to_any(),
            ) < 0
            {
                __min = __j;
            }
        }
        if __min != __i {
            for __b in 0..a2 {
                let __x = __base.offset(__i * a2 + __b).read();
                let __y = __base.offset(__min * a2 + __b).read();
                elem!(__base, __i * a2 + __b).write(__y);
                elem!(__base, __min * a2 + __b).write(__x);
            }
        }
    }
}
