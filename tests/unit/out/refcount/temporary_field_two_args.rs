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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Inner {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
        Inner::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        {
            Constructor::constructor(
                (field_ptr!(__return.clone(), values)),
                (({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                                __tmp_1.decay()
                            },
                            3
                        )))
                    );
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),),
            );
            {
                Constructor::constructor(
                    (field_ptr!(field_ptr!(__return.clone(), inner), values)),
                    (({
                        temporary!(
                            __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                                {
                                    temporary!(
                                        __tmp_3 = Rc::new(RefCell::new(Box::new([4, 5, 6,])))
                                    );
                                    __tmp_3.decay()
                                },
                                3
                            )))
                        );
                        __tmp_2.as_pointer()
                    })
                    .bind_parameter_object(),),
                );
            };
        }
    };
    return;
}
pub fn two_1(a: Ptr<CxxVector<i32>>, b: Ptr<CxxVector<i32>>) -> i32 {
    return ({ (CxxVector::element_const(((a).clone()).bind_lvalue_const(), 0_usize).read()) } + {
        (CxxVector::element_const(((b).clone()).bind_lvalue_const(), 2_usize).read())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_5: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                two_1(
                    (match {
                        temporary!(__tmp_5, ({ make_0(__tmp_5.as_pointer(),) }));
                        __tmp_5.as_pointer()
                    } {
                        __tmp_4 => field_ptr!(__tmp_4, values),
                    }),
                    (match {
                        temporary!(__tmp_7, ({ make_0(__tmp_7.as_pointer(),) }));
                        __tmp_7.as_pointer()
                    } {
                        __tmp_6 => field_ptr!(field_ptr!(__tmp_6, inner), values),
                    }),
                )
            })
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
