extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(mut x: i32) -> i32 {
    return x;
}
pub fn ptr_1(mut x: Ptr<i32>) -> Ptr<i32> {
    return x;
}
pub fn bar_2(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = x.as_pointer();
    return LvalueRef::bind((x).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct X1 {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct X2 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: Ptr<X1>,
}
impl X2 {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<X1> {
        let this = this.as_pointer();
        return LvalueRef::bind((this.with(|__s| __s.v.clone())).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct X3 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: Ptr<X2>,
}
impl X3 {
    pub fn get(this: LvalueRef<Self>) -> Ptr<X2> {
        let this = this.as_pointer();
        return this.with(|__s| __s.v.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct X4 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: X3,
}
impl X4 {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<X3> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, v));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(0));
    let x2: Value<i32> = Rc::new(RefCell::new(({ foo_0({ (*x1.borrow()) }) })));
    let x3: Value<i32> = Rc::new(RefCell::new(
        ((({ foo_0({ (*x2.borrow()) }) }) + ({ foo_0({ (*x1.borrow()) }) })) + 1),
    ));
    (*x2.borrow_mut()) += 1;
    let __rhs = ({ foo_0({ (*x1.borrow()) }) });
    (*x2.borrow_mut()) += __rhs;
    let __rhs = ((({ foo_0({ (*x2.borrow()) }) }) + ({ foo_0({ (*x3.borrow()) }) })) + 1);
    (*x3.borrow_mut()) += __rhs;
    let mut p1: Ptr<i32> = (x1.as_pointer());
    let mut p2: Ptr<i32> = ({ ptr_1((p1).clone()) });
    p1 = (p2).clone();
    p2 = ({ ptr_1((p1).clone()) });
    let r1: Ptr<i32> = x1.as_pointer();
    let r2: Ptr<i32> = ({ bar_2(LvalueRef::bind(x1.as_pointer())) }).as_pointer();
    let r3: Ptr<i32> = ({ bar_2(LvalueRef::bind((r1).clone())) }).as_pointer();
    {
        let __rhs = { (*x1.borrow()) };
        r2.with_mut(|__v| *__v = *__v + __rhs)
    };
    {
        let __rhs = (r1.read());
        r3.with_mut(|__v| *__v = *__v + __rhs)
    };
    let mut x4: i32 = ((({ foo_0({ (*x3.borrow()) }) }) + (({ ptr_1((x3.as_pointer())) }).read()))
        + (({ bar_2(LvalueRef::bind(x2.as_pointer())) })
            .as_pointer()
            .read()));
    let a: Value<X1> = Rc::new(RefCell::new(X1 { v: 0 }));
    let b: Value<X2> = Rc::new(RefCell::new(X2 { v: a.as_pointer() }));
    let mut c: X3 = X3 {
        v: (b.as_pointer()),
    };
    let d: Value<X4> = Rc::new(RefCell::new(X4 { v: (c).clone() }));
    field!({ (*d.borrow()).v.v.clone() }.with(|__s| __s.v.clone()), v).write(0);
    field!(
        ({
            X2::get(LvalueRef::bind(
                ({
                    X3::get(LvalueRef::bind(
                        ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                    ))
                }),
            ))
        })
        .as_pointer(),
        v
    )
    .write(0);
    (*d.borrow_mut()).v.v = (b.as_pointer());
    let r4: Ptr<i32> = field_ptr!(
        ({
            X2::get(LvalueRef::bind(
                ({
                    X3::get(LvalueRef::bind(
                        ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                    ))
                }),
            ))
        })
        .as_pointer(),
        v
    );
    let r5: Ptr<X1> = ({
        X2::get(LvalueRef::bind(
            ({
                X3::get(LvalueRef::bind(
                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                ))
            }),
        ))
    })
    .as_pointer();
    let mut p: Ptr<X2> = ({
        X3::get(LvalueRef::bind(
            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
        ))
    });
    let r6: Ptr<X3> = ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer();
    let r7: Ptr<X3> = field_ptr!(d.as_pointer(), v);
    let r8: Ptr<i32> = field_ptr!(
        ({
            X2::get(LvalueRef::bind(
                ({ X3::get(LvalueRef::bind(field_ptr!(d.as_pointer(), v))) }),
            ))
        })
        .as_pointer(),
        v
    );
    let mut x5: i32 = ({
        X2::get(LvalueRef::bind(
            ({
                X3::get(LvalueRef::bind(
                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                ))
            }),
        ))
    })
    .as_pointer()
    .with(|__s| __s.v);
    {
        ({ bar_2(LvalueRef::bind(x1.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 10)
    };
    ({ bar_2(LvalueRef::bind(x1.as_pointer())) })
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    let mut bar_out: i32 = (({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer()
    .read());
    let mut bar_inc: i32 = ({ bar_2(LvalueRef::bind(x1.as_pointer())) })
        .as_pointer()
        .with_mut(|__v| __v.prefix_inc().clone());
    bar_inc = ({ bar_2(LvalueRef::bind(x1.as_pointer())) })
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    bar_inc = (((({ bar_2(LvalueRef::bind(x1.as_pointer())) })
        .as_pointer()
        .read())
        + ({ foo_0(x4) }))
        + 1);
    {
        ({
            bar_2(LvalueRef::bind(field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )))
        })
        .as_pointer()
        .with_mut(|__v| *__v = *__v + 10)
    };
    ({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    let mut bar_inc2: i32 = ({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer()
    .with_mut(|__v| __v.prefix_inc().clone());
    bar_inc2 = ({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    ({ ptr_1((x1.as_pointer())) }).with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        ({ ptr_1((x1.as_pointer())) }).with_mut(|__v| *__v = *__v + 1)
    };
    ({
        ptr_1(
            (field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )),
        )
    })
    .with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        ({
            ptr_1(
                (field_ptr!(
                    ({
                        X2::get(LvalueRef::bind(
                            ({
                                X3::get(LvalueRef::bind(
                                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                                ))
                            }),
                        ))
                    })
                    .as_pointer(),
                    v
                )),
            )
        })
        .with_mut(|__v| *__v = *__v + 1)
    };
    {
        ({
            ptr_1(
                (field_ptr!(
                    ({
                        X2::get(LvalueRef::bind(
                            ({
                                X3::get(LvalueRef::bind(
                                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                                ))
                            }),
                        ))
                    })
                    .as_pointer(),
                    v
                )),
            )
        })
        .with_mut(|__v| *__v = *__v + 1)
    };
    let mut ptr1: i32 = ({
        ptr_1(
            (field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )),
        )
    })
    .with_mut(|__v| __v.postfix_inc());
    let ptr2: Ptr<i32> = ({
        ptr_1(
            (field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )),
        )
    });
    let mut ptr3: Ptr<i32> = ({
        ptr_1(
            (field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )),
        )
    });
    let mut vptr: i32 = (({
        ptr_1(
            (field_ptr!(
                ({
                    X2::get(LvalueRef::bind(
                        ({
                            X3::get(LvalueRef::bind(
                                ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                            ))
                        }),
                    ))
                })
                .as_pointer(),
                v
            )),
        )
    })
    .read());
    let mut pref: Ptr<i32> = (({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer());
    (({
        bar_2(LvalueRef::bind(field_ptr!(
            ({
                X2::get(LvalueRef::bind(
                    ({
                        X3::get(LvalueRef::bind(
                            ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                        ))
                    }),
                ))
            })
            .as_pointer(),
            v
        )))
    })
    .as_pointer())
    .with_mut(|__v| __v.postfix_inc());
    assert!(
        ((((({
            ptr_1(
                (field_ptr!(
                    ({
                        X2::get(LvalueRef::bind(
                            ({
                                X3::get(LvalueRef::bind(
                                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                                ))
                            }),
                        ))
                    })
                    .as_pointer(),
                    v
                )),
            )
        })
        .read())
            + (({
                bar_2(LvalueRef::bind(field_ptr!(
                    ({
                        X2::get(LvalueRef::bind(
                            ({
                                X3::get(LvalueRef::bind(
                                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                                ))
                            }),
                        ))
                    })
                    .as_pointer(),
                    v
                )))
            })
            .as_pointer()
            .read()))
            + ({
                foo_0(
                    ({
                        X2::get(LvalueRef::bind(
                            ({
                                X3::get(LvalueRef::bind(
                                    ({ X4::get(LvalueRef::bind(d.as_pointer())) }).as_pointer(),
                                ))
                            }),
                        ))
                    })
                    .as_pointer()
                    .with(|__s| __s.v),
                )
            }))
            == 54)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
