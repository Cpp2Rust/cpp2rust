extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn ptr_1(mut x: *mut i32) -> *mut i32 {
    return x;
}
pub unsafe fn bar_2(x: *mut i32) -> *mut i32 {
    return x;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct X1 {
    pub v: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct X2 {
    pub v: *mut X1,
}
impl X2 {
    pub unsafe fn get(this: *mut Self) -> *mut X1 {
        return (*this).v;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct X3 {
    pub v: *mut X2,
}
impl X3 {
    pub unsafe fn get(this: *mut Self) -> *mut X2 {
        return (*this).v;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct X4 {
    pub v: X3,
}
impl X4 {
    pub unsafe fn get(this: *mut Self) -> *mut X3 {
        return &mut (*this).v;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 0;
    let mut x2: i32 = (unsafe { foo_0(x1) });
    let mut x3: i32 = (((unsafe { foo_0(x2) }) + (unsafe { foo_0(x1) })) + (1));
    x2 += 1;
    x2 += (unsafe { foo_0(x1) });
    x3 += (((unsafe { foo_0(x2) }) + (unsafe { foo_0(x3) })) + (1));
    let mut p1: *mut i32 = (&mut x1 as *mut i32);
    let mut p2: *mut i32 = (unsafe { ptr_1(p1) });
    p1 = p2;
    p2 = (unsafe { ptr_1(p1) });
    let r1: *mut i32 = &mut x1;
    let r2: *mut i32 = (unsafe { bar_2(&mut x1) });
    let r3: *mut i32 = (unsafe { bar_2(r1) });
    (*r2) += x1;
    (*r3) += (*r1);
    let mut x4: i32 = (((unsafe { foo_0(x3) }) + (*(unsafe { ptr_1((&mut x3 as *mut i32)) })))
        + (*(unsafe { bar_2(&mut x2) })));
    let mut a: X1 = X1 { v: 0 };
    let mut b: X2 = X2 { v: &mut a };
    let mut c: X3 = X3 {
        v: (&mut b as *mut X2),
    };
    let mut d: X4 = X4 { v: c };
    (*(*d.v.v).v).v = 0;
    (*(unsafe {
        X2::get(&raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })))
    }))
    .v = 0;
    d.v.v = (&mut b as *mut X2);
    let r4: *const i32 = &(*(unsafe {
        X2::get(&raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })))
    }))
    .v;
    let r5: *mut X1 = (unsafe {
        X2::get(&raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })))
    });
    let mut p: *mut X2 = (unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) });
    let r6: *mut X3 = (unsafe { X4::get(&raw mut d) });
    let r7: *mut X3 = &mut d.v;
    let r8: *mut i32 =
        &mut (*(unsafe { X2::get(&raw mut (*(unsafe { X3::get(&raw mut d.v) }))) })).v;
    let mut x5: i32 = (*(unsafe {
        X2::get(&raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })))
    }))
    .v;
    (*(unsafe { bar_2(&mut x1) })) += 10;
    (*(unsafe { bar_2(&mut x1) })).postfix_inc();
    let mut bar_out: i32 = (*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    }));
    let mut bar_inc: i32 = (*(*(unsafe { bar_2(&mut x1) })).prefix_inc());
    bar_inc = (*(unsafe { bar_2(&mut x1) })).postfix_inc();
    bar_inc = (((*(unsafe { bar_2(&mut x1) })) + (unsafe { foo_0(x4) })) + (1));
    (*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    })) += 10;
    (*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    }))
    .postfix_inc();
    let mut bar_inc2: i32 = (*(*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    }))
    .prefix_inc());
    bar_inc2 = (*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    }))
    .postfix_inc();
    (*(unsafe { ptr_1((&mut x1 as *mut i32)) })).prefix_inc();
    (*(unsafe { ptr_1((&mut x1 as *mut i32)) })) += 1;
    (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    }))
    .prefix_inc();
    (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    })) += 1;
    (*(&mut (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    })) as *mut i32)) += 1;
    let mut ptr1: i32 = (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    }))
    .postfix_inc();
    let ptr2: *mut i32 = &mut (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    }));
    let mut ptr3: *mut i32 = (&mut (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    })) as *mut i32);
    let mut vptr: i32 = (*(unsafe {
        ptr_1(
            (&mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v as *mut i32),
        )
    }));
    let mut pref: *mut i32 = (unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    });
    (*(unsafe {
        bar_2(
            &mut (*(unsafe {
                X2::get(
                    &raw mut (*(unsafe { X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) }))) })),
                )
            }))
            .v,
        )
    }))
    .postfix_inc();
    assert!(
        ((((*(unsafe {
            ptr_1(
                (&mut (*(unsafe {
                    X2::get(
                        &raw mut (*(unsafe {
                            X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) })))
                        })),
                    )
                }))
                .v as *mut i32),
            )
        })) + (*(unsafe {
            bar_2(
                &mut (*(unsafe {
                    X2::get(
                        &raw mut (*(unsafe {
                            X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) })))
                        })),
                    )
                }))
                .v,
            )
        }))) + (unsafe {
            foo_0(
                (*(unsafe {
                    X2::get(
                        &raw mut (*(unsafe {
                            X3::get(&raw mut (*(unsafe { X4::get(&raw mut d) })))
                        })),
                    )
                }))
                .v,
            )
        })) == (54))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
