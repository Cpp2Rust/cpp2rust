#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copyCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0))
        });
        __static
    }
});
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<HasConstexprCtor >>)]
pub struct HasConstexprCtor {
    pub m: i32,
}
impl HasConstexprCtor {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) = 0;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).m).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<HasConstexprCtor>>) {
        let o = (o.as_ptr() as *const HasConstexprCtor);
        (&raw mut (*this).m).write((*o).m);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)).prefix_inc();
    }
}
pub static mut ctorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1))
        });
        __static
    }
});
pub static mut copyCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2))
        });
        __static
    }
});
pub static mut dtorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3))
        });
        __static
    }
});
pub static mut useCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<LifetimeTracked >>)]
pub struct LifetimeTracked {
    pub uses: i32,
}
impl LifetimeTracked {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2))
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)).prefix_inc();
    }
    pub unsafe fn use_(this: *const Self) {
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)).prefix_inc();
    }
}
pub unsafe fn test_5() {
    HasConstexprCtor::reset();
    let mut arr: [HasConstexprCtor; 2] = ZeroInitialization::zero_init();
    {
        HasConstexprCtor::constructor_1(&raw mut (*&raw mut arr)[0], 3);
        HasConstexprCtor::constructor_1(&raw mut (*&raw mut arr)[1], 4);
    };
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return ({
                let mut __v: [HasConstexprCtor; 2] = ZeroInitialization::zero_init();
                {
                    HasConstexprCtor::constructor_1(&raw mut (*&raw mut __v)[0], 3);
                    HasConstexprCtor::constructor_1(&raw mut (*&raw mut __v)[1], 4);
                };
                __v
            })[(1) as usize]
                .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call()) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub unsafe fn test_6() {
    HasConstexprCtor::reset();
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return ({
                let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                HasConstexprCtor::constructor_1(&raw mut __v, 5);
                __v
            })
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub unsafe fn test_7() {
    HasConstexprCtor::reset();
    object!(k1, HasConstexprCtor::constructor_1(7));
    object!(k2, HasConstexprCtor::constructor_1(9));
    let mut f: FnPtr<fn(bool) -> i32> = FnPtr::<fn(bool) -> i32>::new(|mut b: bool| -> i32 {
        unsafe {
            return (if b {
                ({
                    let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                    HasConstexprCtor::constructor_1(&raw mut __v, 7);
                    __v
                })
            } else {
                ({
                    let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                    HasConstexprCtor::constructor_1(&raw mut __v, 9);
                    __v
                })
            })
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call(true,)) == (7)));
    assert!(((f.call(false,)) == (9)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub static mut left_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut left_8))
        });
        __static
    }
});
pub unsafe fn test_9() {
    HasConstexprCtor::reset();
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)).prefix_inc();
                ({
                    let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                    HasConstexprCtor::constructor_1(&raw mut __v, 5);
                    __v
                })
            }
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (0)));
    assert!(((f.call()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub static mut derived_calls_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut derived_calls_10,
            ))
        });
        __static
    }
});
pub unsafe trait p4_1_pure_virtual_without_definition_HasPureVirtual {
    unsafe fn f(&mut self);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Copyable, Constructors,
)]
#[constructor(constructor_1)]
pub struct p4_1_pure_virtual_without_definition_OverridesPureVirtual {}
impl p4_1_pure_virtual_without_definition_OverridesPureVirtual {
    pub unsafe fn constructor_1(this: *mut Self) {}
}
pub unsafe fn test_11() {
    object!(
        d,
        p4_1_pure_virtual_without_definition_OverridesPureVirtual::constructor_1()
    );
    let mut p: *mut dyn p4_1_pure_virtual_without_definition_HasPureVirtual =
        (&mut d as *mut p4_1_pure_virtual_without_definition_OverridesPureVirtual);
    (*p).f();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)) == (1)));
}
pub static mut global_12: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut global_12))
            });
            __static
        }
    });
pub unsafe fn test_13() {
    LifetimeTracked::reset();
    let r: *mut LifetimeTracked = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12));
    let mut f: FnPtr<fn()> = FnPtr::<fn()>::new(|| unsafe {
        LifetimeTracked::use_(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)),
        );
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    f.call();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)).uses) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
}
pub unsafe fn test_14() {
    LifetimeTracked::reset();
    object!(t, LifetimeTracked::constructor_1());
    let r: *mut LifetimeTracked = &mut t;
    let mut f: FnPtr<fn()> = lambda!(
        {
            let r: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_2(&raw mut __v, LvalueRef::bind(r));
                __v
            };
        },
        || {
            LifetimeTracked::use_(&raw const r);
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe { Destructible::destroy(__p) });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    f.call();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (1)));
    assert!(((t.uses) == (0)));
}
pub unsafe fn test_15() {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> *const i32> = lambda!(
        {
            let n: i32 = n;
        },
        || -> *const i32 {
            return (&n as *const i32);
        }
    );
    assert!(((f.call()) != (&n as *const i32)));
    assert!(((*f.call()) == (5)));
}
pub unsafe fn test_16() {
    HasConstexprCtor::reset();
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            let k: HasConstexprCtor = {
                let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                HasConstexprCtor::constructor_2(&raw mut __v, LvalueRef::bind(&k));
                __v
            };
        },
        || -> i32 {
            object!(c, HasConstexprCtor::constructor_2(LvalueRef::bind(&k)));
            return c.m;
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (1)));
    assert!(((f.call()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (2)));
}
pub unsafe fn test_17() {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return (5);
        }
    });
    assert!(((f.call()) == (5)));
}
pub static mut copies_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copies_18))
        });
        __static
    }
});
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember >>)]
pub struct p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub value: i32,
    pub scratch: i32,
}
impl p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
        (&raw mut (*this).scratch).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        o: LvalueRef<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember>>,
    ) {
        let o = (o.as_ptr() as *const p5_2_mutable_subobject_is_odr_used_HasMutableMember);
        (&raw mut (*this).value).write((*o).value);
        (&raw mut (*this).scratch).write((*o).scratch);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
    }
}
pub unsafe fn test_19() {
    object!(
        k,
        p5_2_mutable_subobject_is_odr_used_HasMutableMember::constructor_1(5)
    );
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            let k: p5_2_mutable_subobject_is_odr_used_HasMutableMember = {
                let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
                    ZeroInitialization::zero_init();
                p5_2_mutable_subobject_is_odr_used_HasMutableMember::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(&k),
                );
                __v
            };
        },
        || -> i32 {
            return k.value;
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
    assert!(((f.call()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    pub a: LifetimeTracked,
    pub b: LifetimeTracked,
}
impl p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).a);
        LifetimeTracked::constructor_1(&raw mut (*this).b);
    }
}
pub unsafe fn test_20() {
    LifetimeTracked::reset();
    object!(
        p,
        p6_unevaluated_binding_needs_no_capture_HasTwoMembers,
        |p| {
            LifetimeTracked::constructor_1(&raw mut (*p).a);
            LifetimeTracked::constructor_1(&raw mut (*p).b);
        }
    );
    let __decomp_21: *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers = &mut p;
    let mut f: FnPtr<fn() -> usize> = FnPtr::<fn() -> usize>::new(|| -> usize {
        unsafe {
            return ::std::mem::size_of::<LifetimeTracked>();
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((f.call()) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p7_member_access_captures_this_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
    pub n: i32,
}
impl p7_member_access_captures_this_HasMemberUsedInLambda {
    pub unsafe fn makeLambda(this: *mut Self) -> FnPtr<fn() -> i32> {
        return lambda!(
            {
                let this_: *mut p7_member_access_captures_this_HasMemberUsedInLambda = this;
            },
            || -> i32 {
                LifetimeTracked::use_(&raw const (*this_).x);
                return (*this_).n;
            }
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).x);
        (&raw mut (*this).n).write(1);
    }
}
pub unsafe fn test_22() {
    LifetimeTracked::reset();
    object!(
        c,
        p7_member_access_captures_this_HasMemberUsedInLambda::constructor_1()
    );
    let mut f: FnPtr<fn() -> i32> =
        p7_member_access_captures_this_HasMemberUsedInLambda::makeLambda(&raw mut c);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((f.call()) == (1)));
    assert!(((c.x.uses) == (1)));
    c.n = 10;
    assert!(((f.call()) == (10)));
    assert!(((c.x.uses) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
}
impl p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub unsafe fn sizer(this: *mut Self) -> FnPtr<fn() -> usize> {
        return FnPtr::<fn() -> usize>::new(|| -> usize {
            unsafe {
                return ::std::mem::size_of::<LifetimeTracked>();
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).x);
    }
}
pub unsafe fn test_23() {
    LifetimeTracked::reset();
    object!(
        c,
        p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::constructor_1()
    );
    let mut f: FnPtr<fn() -> usize> =
        p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::sizer(&raw mut c);
    assert!(((f.call()) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut noisy_calls_24: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut noisy_calls_24,
            ))
        });
        __static
    }
});
pub unsafe fn noisy_25() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)).prefix_inc();
    return 1;
}
pub unsafe fn test_26() {
    LifetimeTracked::reset();
    assert!(
        ((::std::mem::size_of::<LifetimeTracked>()) == (::std::mem::size_of::<LifetimeTracked>()))
    );
    assert!(((::std::mem::size_of::<i32>()) == (::std::mem::size_of::<i32>())));
    assert!(!(false));
    assert!(!(false));
    let mut n: i32 = 3;
    assert!(((n) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((noisy_25()) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (1)));
}
pub static mut t_ctors_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p9_destructor_not_potentially_invoked_HasUndefinedDestructor {}
impl p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)).prefix_inc();
    }
}
pub unsafe fn test_28() {
    let mut p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = {
        let __p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = Box::leak(
            Box::new(<p9_destructor_not_potentially_invoked_HasUndefinedDestructor>::zero_init()),
        );
        p9_destructor_not_potentially_invoked_HasUndefinedDestructor::constructor_1(__p);
        __p
    };
    assert!(!((p).is_null()));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)) == (1)));
}
pub static mut ctor_calls_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29))
        });
        __static
    }
});
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub value: i32,
}
impl p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(3);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)).prefix_inc();
    }
}
pub unsafe fn read_30(object: *const p9_unused_copy_constructor_HasUndefinedCopyCtor) -> i32 {
    return (*object).value;
}
pub unsafe fn test_31() {
    object!(
        a,
        p9_unused_copy_constructor_HasUndefinedCopyCtor::constructor_1()
    );
    assert!(((read_30(&a,)) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)) == (1)));
}
pub static mut m_ctors_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyConstructible,
    Movable,
    Constructors,
)]
#[constructor(constructor_1)]
pub struct p9_unused_implicit_assignment_HasUndefinedCopyAssignment {}
impl p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Copyable, Constructors,
)]
#[constructor(constructor_1)]
pub struct p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment {
    pub m: p9_unused_implicit_assignment_HasUndefinedCopyAssignment,
}
impl p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment {
    pub unsafe fn constructor_1(this: *mut Self) {
        p9_unused_implicit_assignment_HasUndefinedCopyAssignment::constructor_1(&raw mut (*this).m);
    }
}
pub unsafe fn test_33() {
    object!(
        a,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment::constructor_1()
    );
    object!(
        b,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment::constructor_1()
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)) == (2)));
}
pub static mut else_runs_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34))
        });
        __static
    }
});
pub unsafe fn g_35() {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)).prefix_inc();
    }
}
pub unsafe fn test_36() {
    LifetimeTracked::reset();
    g_35();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut else_runs_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37))
        });
        __static
    }
});
pub unsafe fn g_38(mut _a0: i32) {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
}
pub unsafe fn g_39(mut _a0: libc::c_char) {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
}
pub unsafe fn test_40() {
    LifetimeTracked::reset();
    g_38(1);
    g_39(('c' as libc::c_char));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut else_runs_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41))
        });
        __static
    }
});
pub unsafe fn g_43() {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)).prefix_inc();
    }
}
pub unsafe fn test_44() {
    LifetimeTracked::reset();
    g_43();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut g_calls_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45))
        });
        __static
    }
});
pub unsafe fn g_46() {
    {}
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)).prefix_inc();
}
pub unsafe fn test_47() {
    g_46();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)) == (1)));
}
pub static mut x1_48: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: *mut p13_pointer_to_incomplete_class_X = std::ptr::null_mut();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut x1_48))
            });
            __static
        }
    });
pub static mut x2_49: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: *mut p13_pointer_to_incomplete_class_X = std::ptr::null_mut();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut x2_49))
            });
            __static
        }
    });
pub unsafe fn identity_50(
    mut p: *mut p13_pointer_to_incomplete_class_X,
) -> *mut p13_pointer_to_incomplete_class_X {
    return p;
}
pub unsafe fn test_51() {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)).is_null());
    assert!(
        ((identity_50((*std::cell::LazyCell::force_mut(&mut *&raw mut x2_49)),))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)))
    );
    let mut pp: *mut *mut p13_pointer_to_incomplete_class_X =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48))
            as *mut *mut p13_pointer_to_incomplete_class_X);
    assert!((*pp).is_null());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    test_6();
    test_7();
    test_9();
    test_11();
    test_13();
    test_14();
    test_15();
    test_16();
    test_17();
    test_19();
    test_20();
    test_22();
    test_23();
    test_26();
    test_28();
    test_31();
    test_33();
    test_36();
    test_40();
    test_44();
    test_47();
    test_51();
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct p13_pointer_to_incomplete_class_X;
impl Destructible for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    unsafe fn destroy(this: *mut Self) {
        unreachable!(
            "p9_destructor_not_potentially_invoked_HasUndefinedDestructor::destroy is never defined"
        )
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p9_unused_copy_constructor_HasUndefinedCopyCtor {
    unsafe fn constructor(this: *mut Self, _: (LvalueRef<Const<Self>>,)) {
        unreachable!(
            "p9_unused_copy_constructor_HasUndefinedCopyCtor::copy_constructor is never defined"
        )
    }
}
impl CopyAssignable for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    unsafe fn copy_assign(this: *mut Self, _: LvalueRef<Const<Self>>) -> *mut Self {
        unreachable!(
            "p9_unused_implicit_assignment_HasUndefinedCopyAssignment::copy_assign is never defined"
        )
    }
}
unsafe impl p4_1_pure_virtual_without_definition_HasPureVirtual
    for p4_1_pure_virtual_without_definition_OverridesPureVirtual
{
    unsafe fn f(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)).prefix_inc();
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copyCount_0);
    std::cell::LazyCell::force(&*&raw const ctorCount_1);
    std::cell::LazyCell::force(&*&raw const copyCount_2);
    std::cell::LazyCell::force(&*&raw const dtorCount_3);
    std::cell::LazyCell::force(&*&raw const useCount_4);
    std::cell::LazyCell::force(&*&raw const left_8);
    std::cell::LazyCell::force(&*&raw const derived_calls_10);
    std::cell::LazyCell::force(&*&raw const global_12);
    std::cell::LazyCell::force(&*&raw const copies_18);
    std::cell::LazyCell::force(&*&raw const noisy_calls_24);
    std::cell::LazyCell::force(&*&raw const t_ctors_27);
    std::cell::LazyCell::force(&*&raw const ctor_calls_29);
    std::cell::LazyCell::force(&*&raw const m_ctors_32);
    std::cell::LazyCell::force(&*&raw const else_runs_34);
    std::cell::LazyCell::force(&*&raw const else_runs_37);
    std::cell::LazyCell::force(&*&raw const else_runs_41);
    std::cell::LazyCell::force(&*&raw const g_calls_45);
    std::cell::LazyCell::force(&*&raw const x1_48);
    std::cell::LazyCell::force(&*&raw const x2_49);
}
