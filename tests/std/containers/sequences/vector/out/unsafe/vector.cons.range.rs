#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut constructions_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Foo {
    pub v: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, kv: LvalueRef<Const<(i32, i32)>>) {
        let kv = (kv.as_ptr() as *const (i32, i32));
        (&raw mut (*this).v).write(
            (*(((&raw const (*(kv as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
                as *const i32)),
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<Foo>>) {
        let other = (other.as_ptr() as *const Foo);
        (&raw mut (*this).v).write((*other).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<Foo>) {
        let other = (other.as_ptr() as *mut Foo);
        (&raw mut (*this).v).write((*other).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
pub unsafe fn test_2() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) = 0;
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = CxxVector::<Foo, CxxAllocator<Foo>>::end((v).bind_lvalue());
            CxxVector::<Foo, CxxAllocator<Foo>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_0 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_1 = src.as_mut_ptr().offset((5) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (1)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (5)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (0)));
}
pub unsafe fn test_3() {
    let mut src: Map<i32, (i32, i32)> = Map::new();
    let _dtor_src = std::mem::DropGuard::new(&raw mut src, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut k: i32 = 1;
        'loop_: while ((k) <= (5)) {
            'for_body: {
                (*(((src).subscript(&(k), || 0_i32)).as_ptr() as *mut i32)) = ((k) * (10));
            }
            k.prefix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) = 0;
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_2: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = CxxVector::<Foo, CxxAllocator<Foo>>::end((v).bind_lvalue());
            CxxVector::<Foo, CxxAllocator<Foo>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_2, (&raw mut __tmp_2).write((src).begin())))
                    .bind_parameter_object(),
                (temporary!(__tmp_3, (&raw mut __tmp_3).write((src).end())))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (10)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (50)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (0)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p10_input_iterators_Input {
    pub p: *mut i32,
}
impl p10_input_iterators_Input {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const p10_input_iterators_Input);
        return LvalueRef::bind(&mut (*(*this).p));
    }
    pub unsafe fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p10_input_iterators_Input> {
        let this = (this.as_ptr() as *mut p10_input_iterators_Input);
        (*this).p.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p10_input_iterators_Input {
        let this = (this.as_ptr() as *mut p10_input_iterators_Input);
        let mut old: p10_input_iterators_Input = (*this);
        (*this).p.prefix_inc();
        return old;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p10_input_iterators_Input);
        let other = (other.as_ptr() as *const p10_input_iterators_Input);
        return (((*this).p) == ((*other).p));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p10_input_iterators_Input);
        let other = (other.as_ptr() as *const p10_input_iterators_Input);
        return (((*this).p) != ((*other).p));
    }
}
impl IteratorTraits for p10_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = *mut i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn test_4() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) = 0;
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_4: p10_input_iterators_Input = ZeroInitialization::zero_init());
        temporary!(__tmp_5: p10_input_iterators_Input = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = CxxVector::<Foo, CxxAllocator<Foo>>::end((v).bind_lvalue());
            CxxVector::<Foo, CxxAllocator<Foo>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_4 = p10_input_iterators_Input {
                        p: src.as_mut_ptr(),
                    }
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_5 = p10_input_iterators_Input {
                        p: src.as_mut_ptr().offset((5) as isize),
                    }
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (1)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (5)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) == (5)));
}
pub static mut live_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p10_non_trivial_input_iterators_Input {
    pub p: *mut i32,
}
impl p10_non_trivial_input_iterators_Input {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).p).write(p);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_5)).prefix_inc();
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) {
        let other = (other.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        (&raw mut (*this).p).write((*other).p);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_5)).prefix_inc();
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        return LvalueRef::bind(&mut (*(*this).p));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<p10_non_trivial_input_iterators_Input> {
        let this = (this.as_ptr() as *mut p10_non_trivial_input_iterators_Input);
        (*this).p.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        __return: *mut p10_non_trivial_input_iterators_Input,
        mut _a0: i32,
    ) {
        let this = (this.as_ptr() as *mut p10_non_trivial_input_iterators_Input);
        object!(
            old,
            p10_non_trivial_input_iterators_Input::constructor_2(LvalueRef::bind(&(*this)))
        );
        (*this).p.prefix_inc();
        p10_non_trivial_input_iterators_Input::constructor_2(__return, LvalueRef::bind(&old));
        return;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        let other = (other.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        return (((*this).p) == ((*other).p));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        let other = (other.as_ptr() as *const p10_non_trivial_input_iterators_Input);
        return (((*this).p) != ((*other).p));
    }
}
impl Destructible for p10_non_trivial_input_iterators_Input {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p10_non_trivial_input_iterators_Input);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_5)).prefix_dec();
    }
}
impl IteratorTraits for p10_non_trivial_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = *mut i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn test_6() {
    let mut src: [i32; 3] = [1, 2, 3];
    object!(
        first,
        p10_non_trivial_input_iterators_Input::constructor_1(src.as_mut_ptr())
    );
    object!(
        last,
        p10_non_trivial_input_iterators_Input::constructor_1(src.as_mut_ptr().offset((3) as isize))
    );
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_6: p10_non_trivial_input_iterators_Input = ZeroInitialization::zero_init());
        temporary!(__tmp_7: p10_non_trivial_input_iterators_Input = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = CxxVector::<Foo, CxxAllocator<Foo>>::end((v).bind_lvalue());
            CxxVector::<Foo, CxxAllocator<Foo>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_6,
                    p10_non_trivial_input_iterators_Input::constructor_2(
                        &raw mut __tmp_6,
                        LvalueRef::bind(&first)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_7,
                    p10_non_trivial_input_iterators_Input::constructor_2(
                        &raw mut __tmp_7,
                        LvalueRef::bind(&last)
                    )
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (1)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Foo))
                .v)
                == (3)))
    );
    assert!(
        (((first.p) == (src.as_mut_ptr()))
            && ((last.p) == (src.as_mut_ptr().offset((3) as isize))))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut live_5)) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    test_4();
    test_6();
    return 0;
}
impl Constructor<(LvalueRef<i32>,)> for Foo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        Foo::constructor_1(__return, (*args));
    }
}
impl Constructor<(LvalueRef<(i32, i32)>,)> for Foo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<(i32, i32)>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut (i32, i32));
        Foo::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Foo::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Swappable for p10_input_iterators_Input {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue())
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p10_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p10_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p10_input_iterators_Input {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for p10_non_trivial_input_iterators_Input {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue())
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p10_non_trivial_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p10_non_trivial_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p10_non_trivial_input_iterators_Input {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_input_iterators_Input
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_input_iterators_Input
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_non_trivial_input_iterators_Input
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_non_trivial_input_iterators_Input
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p10_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p10_non_trivial_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        p10_non_trivial_input_iterators_Input::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p10_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p10_non_trivial_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        p10_non_trivial_input_iterators_Input::constructor_2(__return, LvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const constructions_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
    std::cell::LazyCell::force(&*&raw const live_5);
}
