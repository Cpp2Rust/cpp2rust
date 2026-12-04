// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Overload resolution for initialization ([over.match.ctor], [over.match.copy],
// [over.match.conv], [over.best.ics], [over.ics.rank], [over.match.best]), done
// at run time over the constructors and conversion functions that each type
// lists in its table, such that generic code initializes objects of types it
// does not know as C++ does.

use std::any::TypeId;
use std::cmp::Ordering;
use std::ffi::c_void;

use crate::initialization::ZeroInitializationUnsafe as _;
use crate::rc::Ptr;
use crate::reference::{
    Const, LvalueRef, LvalueRefUnsafe, ParameterObject, ParameterObjectUnsafe, Pointer,
    PointerUnsafe, RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;
use crate::void::AnyPtr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arithmetic {
    Bool,
    Signed(u32),
    Unsigned(u32),
    Float(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passing {
    Value,
    LvalueRef,
    ConstLvalueRef,
    RvalueRef,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Lvalue,
    ConstLvalue,
    Rvalue,
}

// A pointer to an object of a type that its table describes: AnyPtr in the
// refcount model, *mut c_void in the unsafe model.
pub trait Erased: Clone + 'static {
    fn read<T: Arithmetical>(&self) -> T;

    fn write<T: Arithmetical>(&self, value: T);
}

// The arithmetic types, which both models read and write by value.
pub trait Arithmetical: ByteRepr + crate::TriviallyCopyable + Copy + 'static {}

impl Erased for AnyPtr {
    fn read<T: Arithmetical>(&self) -> T {
        self.downcast::<T>().read()
    }

    fn write<T: Arithmetical>(&self, value: T) {
        self.downcast::<T>().write(value)
    }
}

impl Erased for *mut c_void {
    fn read<T: Arithmetical>(&self) -> T {
        unsafe { self.cast::<T>().read() }
    }

    fn write<T: Arithmetical>(&self, value: T) {
        unsafe { self.cast::<T>().write(value) }
    }
}

pub struct Param<P> {
    pub table: fn() -> Table<P>,
    pub passing: Passing,
}

// A constructor, whose params are its parameters, or a conversion function,
// whose only param is the object it converts and whose result is the type it
// converts to.
pub struct Candidate<P> {
    pub params: Vec<Param<P>>,
    pub is_explicit: bool,
    pub result: Option<fn() -> Table<P>>,
    // Constructs the object that `to` points to from the objects that args
    // point to, one per parameter.
    pub call: fn(to: P, args: &[P]),
}

pub struct Table<P> {
    pub id: TypeId,
    pub name: &'static str,
    pub arithmetic: Option<Arithmetic>,
    // Allocates zero-initialized storage for an object of the type.
    pub storage: fn() -> P,
    // Destroys the object that a pointer from storage points to and frees it.
    pub release: fn(P),
    // Constructs the object that dst points to from the one that src points
    // to, by the copy constructor or, for move, the move constructor.
    pub copy: fn(dst: P, src: P),
    pub move_from: fn(dst: P, src: P),
    pub constructors: Vec<Candidate<P>>,
    pub conversion_functions: Vec<Candidate<P>>,
    // The type whose objects convert to this type by a qualification
    // conversion ([conv.qual]).
    pub qualification_of: Option<TypeId>,
}

pub trait Conversions: ByteRepr + Sized + 'static {
    fn table() -> Table<AnyPtr>;
}

pub trait ConversionsUnsafe: Sized + 'static {
    fn table() -> Table<*mut c_void>;
}

// T t(args...);
pub trait ConstructibleFrom<Args>: Sized {
    fn construct(this: Ptr<Self>, args: Args);
}

impl<T: Conversions, Args: ArgList> ConstructibleFrom<Args> for T {
    fn construct(this: Ptr<T>, args: Args) {
        initialize(&T::table(), this.to_any(), &args.as_args(), true);
    }
}

// To t = from;
pub trait ConvertibleTo<To>: Sized {
    fn convert(self, to: Ptr<To>);
}

impl<From: AsArg, To: Conversions> ConvertibleTo<To> for From {
    fn convert(self, to: Ptr<To>) {
        initialize(&To::table(), to.to_any(), &[self.as_arg()], false);
    }
}

pub trait ConstructibleFromUnsafe<Args>: Sized {
    /// # Safety
    /// `this` is storage for an object, and `args` refer to live objects.
    unsafe fn construct(this: *mut Self, args: Args);
}

impl<T: ConversionsUnsafe, Args: ArgListUnsafe> ConstructibleFromUnsafe<Args> for T {
    unsafe fn construct(this: *mut T, args: Args) {
        initialize(&T::table(), this.cast(), &args.as_args(), true);
    }
}

pub trait ConvertibleToUnsafe<To>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `self` refers to a live object.
    unsafe fn convert(self, to: *mut To);
}

impl<From: AsArgUnsafe, To: ConversionsUnsafe> ConvertibleToUnsafe<To> for From {
    unsafe fn convert(self, to: *mut To) {
        initialize(&To::table(), to.cast(), &[self.as_arg()], false);
    }
}

// The argument that a reference is, with its value category.
pub trait AsArg {
    fn as_arg(&self) -> Arg<AnyPtr>;
}

impl<T: Conversions> AsArg for LvalueRef<T> {
    fn as_arg(&self) -> Arg<AnyPtr> {
        Arg::lvalue(self.as_pointer())
    }
}

impl<T: Conversions> AsArg for LvalueRef<Const<T>> {
    fn as_arg(&self) -> Arg<AnyPtr> {
        Arg::const_lvalue(self.as_pointer())
    }
}

impl<T: Conversions> AsArg for RvalueRef<T> {
    fn as_arg(&self) -> Arg<AnyPtr> {
        Arg::rvalue(self.as_pointer())
    }
}

pub trait AsArgUnsafe {
    fn as_arg(&self) -> Arg<*mut c_void>;
}

impl<T: ConversionsUnsafe> AsArgUnsafe for LvalueRefUnsafe<T> {
    fn as_arg(&self) -> Arg<*mut c_void> {
        Arg::lvalue_unsafe(self.as_ptr())
    }
}

impl<T: ConversionsUnsafe> AsArgUnsafe for LvalueRefUnsafe<Const<T>> {
    fn as_arg(&self) -> Arg<*mut c_void> {
        Arg::const_lvalue_unsafe(self.as_const_ptr())
    }
}

impl<T: ConversionsUnsafe> AsArgUnsafe for RvalueRefUnsafe<T> {
    fn as_arg(&self) -> Arg<*mut c_void> {
        Arg::rvalue_unsafe(self.as_ptr())
    }
}

pub trait Parameter: Sized {
    fn param() -> Param<AnyPtr>;

    fn bind(object: &AnyPtr) -> Self;
}

impl<T: Conversions + crate::TriviallyCopyable> Parameter for T {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::Value,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        object.downcast::<T>().read()
    }
}

impl<T: Conversions> Parameter for ParameterObject<T> {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::Value,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        ParameterObject::bind(object.downcast::<T>())
    }
}

impl<T: Conversions> Parameter for LvalueRef<T> {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::LvalueRef,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        LvalueRef::bind(object.downcast::<T>())
    }
}

impl<T: Conversions> Parameter for LvalueRef<Const<T>> {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::ConstLvalueRef,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        LvalueRef::bind(object.downcast::<T>())
    }
}

impl<T: Conversions> Parameter for RvalueRef<T> {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::RvalueRef,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        RvalueRef::bind(object.downcast::<T>())
    }
}

impl<T: Conversions> Parameter for RvalueRef<Const<T>> {
    fn param() -> Param<AnyPtr> {
        Param {
            table: T::table,
            passing: Passing::RvalueRef,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        RvalueRef::bind(object.downcast::<T>())
    }
}

impl<T: ByteRepr + 'static> Parameter for Pointer<T>
where
    Ptr<T>: Conversions,
{
    fn param() -> Param<AnyPtr> {
        Param {
            table: <Ptr<T> as Conversions>::table,
            passing: Passing::Value,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        Pointer::bind(object.downcast::<Ptr<T>>().read())
    }
}

fn const_pointer_table<T: ByteRepr + 'static>() -> Table<AnyPtr>
where
    Ptr<T>: Conversions,
{
    Table {
        id: TypeId::of::<Pointer<Const<T>>>(),
        name: "Ptr<Const>",
        qualification_of: Some(TypeId::of::<Ptr<T>>()),
        ..<Ptr<T> as Conversions>::table()
    }
}

impl<T: ByteRepr + 'static> Parameter for Pointer<Const<T>>
where
    Ptr<T>: Conversions,
{
    fn param() -> Param<AnyPtr> {
        Param {
            table: const_pointer_table::<T>,
            passing: Passing::Value,
        }
    }

    fn bind(object: &AnyPtr) -> Self {
        Pointer::bind(object.downcast::<Ptr<T>>().read())
    }
}

pub trait ParameterUnsafe: Sized {
    fn param() -> Param<*mut c_void>;

    /// # Safety
    /// `object` points to a live object of the parameter's table type.
    unsafe fn bind(object: *mut c_void) -> Self;
}

impl<T: ConversionsUnsafe> ParameterUnsafe for T {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::Value,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        unsafe { object.cast::<T>().read() }
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for ParameterObjectUnsafe<T> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::Value,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        ParameterObjectUnsafe::bind(object.cast::<T>())
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for PointerUnsafe<T> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: <*mut T as ConversionsUnsafe>::table,
            passing: Passing::Value,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        PointerUnsafe::bind(unsafe { object.cast::<*mut T>().read() })
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for PointerUnsafe<Const<T>> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: <*const T as ConversionsUnsafe>::table,
            passing: Passing::Value,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        PointerUnsafe::bind(unsafe { object.cast::<*const T>().read() })
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for LvalueRefUnsafe<T> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::LvalueRef,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        LvalueRefUnsafe::bind(object.cast::<T>())
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for LvalueRefUnsafe<Const<T>> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::ConstLvalueRef,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        LvalueRefUnsafe::bind(object.cast::<T>())
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for RvalueRefUnsafe<T> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::RvalueRef,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        RvalueRefUnsafe::bind(object.cast::<T>())
    }
}

impl<T: ConversionsUnsafe> ParameterUnsafe for RvalueRefUnsafe<Const<T>> {
    fn param() -> Param<*mut c_void> {
        Param {
            table: T::table,
            passing: Passing::RvalueRef,
        }
    }

    unsafe fn bind(object: *mut c_void) -> Self {
        RvalueRefUnsafe::bind(object.cast::<T>())
    }
}

// The arguments that a tuple of references is.
pub trait ArgList {
    fn as_args(&self) -> Vec<Arg<AnyPtr>>;
}

pub trait ArgListUnsafe {
    fn as_args(&self) -> Vec<Arg<*mut c_void>>;
}

macro_rules! arg_list {
    ($($name:ident),*) => {
        impl<$($name: AsArg),*> ArgList for ($($name,)*) {
            #[allow(non_snake_case, clippy::vec_init_then_push)]
            fn as_args(&self) -> Vec<Arg<AnyPtr>> {
                let ($($name,)*) = self;
                vec![$($name.as_arg()),*]
            }
        }

        impl<$($name: AsArgUnsafe),*> ArgListUnsafe for ($($name,)*) {
            #[allow(non_snake_case, clippy::vec_init_then_push)]
            fn as_args(&self) -> Vec<Arg<*mut c_void>> {
                let ($($name,)*) = self;
                vec![$($name.as_arg()),*]
            }
        }
    };
}

arg_list!();
arg_list!(A);
arg_list!(A, B);
arg_list!(A, B, C);
arg_list!(A, B, C, D);
arg_list!(A, B, C, D, E);
arg_list!(A, B, C, D, E, F);

pub struct Arg<P> {
    pub table: fn() -> Table<P>,
    pub category: Category,
    pub ptr: P,
}

impl Arg<*mut c_void> {
    pub fn lvalue_unsafe<T: ConversionsUnsafe>(ptr: *mut T) -> Self {
        Self::new_unsafe(ptr, Category::Lvalue)
    }

    pub fn const_lvalue_unsafe<T: ConversionsUnsafe>(ptr: *const T) -> Self {
        Self::new_unsafe(ptr.cast_mut(), Category::ConstLvalue)
    }

    pub fn rvalue_unsafe<T: ConversionsUnsafe>(ptr: *mut T) -> Self {
        Self::new_unsafe(ptr, Category::Rvalue)
    }

    fn new_unsafe<T: ConversionsUnsafe>(ptr: *mut T, category: Category) -> Self {
        Arg {
            table: T::table,
            category,
            ptr: ptr.cast(),
        }
    }
}

impl Arg<AnyPtr> {
    pub fn lvalue<T: Conversions>(ptr: Ptr<T>) -> Self {
        Self::new(ptr, Category::Lvalue)
    }

    pub fn const_lvalue<T: Conversions>(ptr: Ptr<T>) -> Self {
        Self::new(ptr, Category::ConstLvalue)
    }

    pub fn rvalue<T: Conversions>(ptr: Ptr<T>) -> Self {
        Self::new(ptr, Category::Rvalue)
    }

    fn new<T: Conversions>(ptr: Ptr<T>, category: Category) -> Self {
        Arg {
            table: T::table,
            category,
            ptr: ptr.to_any(),
        }
    }
}

// The rank of a standard conversion sequence ([over.ics.scs]/3).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Rank {
    Exact,
    Promotion,
    Conversion,
}

#[derive(Clone, Copy, Debug)]
struct Standard {
    rank: Rank,
    converts: bool,
    qualifies: bool,
    binds_rvalue_ref: bool,
    binds_to_const: bool,
}

impl Standard {
    fn identity() -> Self {
        Standard {
            rank: Rank::Exact,
            converts: false,
            qualifies: false,
            binds_rvalue_ref: false,
            binds_to_const: false,
        }
    }
}

// The function of a user-defined conversion: a constructor of the target or a
// conversion function of the source, at index in its table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UserFunction {
    Constructor(usize),
    ConversionFunction(usize),
}

// An implicit conversion sequence ([over.best.ics]).
#[derive(Clone, Copy, Debug)]
enum Sequence {
    Standard(Standard),
    User {
        function: UserFunction,
        after: Standard,
    },
}

fn promotes(from: Arithmetic, to: Arithmetic) -> bool {
    use Arithmetic::*;
    match (from, to) {
        (Bool, Signed(32)) => true,
        (Signed(bits), Signed(32)) | (Unsigned(bits), Signed(32)) => bits < 32,
        (Float(32), Float(64)) => true,
        _ => false,
    }
}

// The standard conversion from an object of type from to one of type to, if
// there is one ([conv]).
fn standard<P: Erased>(from: &Table<P>, to: &Table<P>) -> Option<Standard> {
    if from.id == to.id {
        return Some(Standard::identity());
    }
    if to.qualification_of == Some(from.id) {
        return Some(Standard {
            qualifies: true,
            ..Standard::identity()
        });
    }
    let (from_kind, to_kind) = (from.arithmetic?, to.arithmetic?);
    Some(Standard {
        rank: if promotes(from_kind, to_kind) {
            Rank::Promotion
        } else {
            Rank::Conversion
        },
        converts: true,
        qualifies: false,
        binds_rvalue_ref: false,
        binds_to_const: false,
    })
}

// The binding of a parameter to the result of a standard conversion of an
// argument of the given category ([dcl.init.ref]/5).
fn bind(mut standard: Standard, category: Category, passing: Passing) -> Option<Standard> {
    match passing {
        Passing::Value => {}
        Passing::LvalueRef => {
            if standard.converts || category != Category::Lvalue {
                return None;
            }
        }
        Passing::ConstLvalueRef => standard.binds_to_const = category != Category::ConstLvalue,
        Passing::RvalueRef => {
            if !standard.converts && category != Category::Rvalue {
                return None;
            }
            standard.binds_rvalue_ref = true;
        }
    }
    Some(standard)
}

// The conversion sequence that initializes a parameter from an argument
// ([over.best.ics]); only standard conversions if standard_only
// ([over.best.ics]/4).
fn parameter_sequence<P: Erased>(
    arg: &Table<P>,
    category: Category,
    param: &Param<P>,
    standard_only: bool,
) -> Option<Sequence> {
    let target = (param.table)();
    if let Some(standard) = standard(arg, &target).and_then(|s| bind(s, category, param.passing)) {
        return Some(Sequence::Standard(standard));
    }
    if standard_only || param.passing == Passing::LvalueRef {
        return None;
    }
    user_sequence(arg, category, &target, false)
}

// The best user-defined conversion from an object of type arg to one of type
// target ([over.match.copy], [over.match.conv]).
fn user_sequence<P: Erased>(
    arg: &Table<P>,
    category: Category,
    target: &Table<P>,
    allow_explicit: bool,
) -> Option<Sequence> {
    let mut viable: Vec<(Sequence, Vec<Sequence>)> = Vec::new();
    for (index, ctor) in target.constructors.iter().enumerate() {
        if ctor.params.len() != 1 || (ctor.is_explicit && !allow_explicit) {
            continue;
        }
        if let Some(first) = parameter_sequence(arg, category, &ctor.params[0], true) {
            let sequence = Sequence::User {
                function: UserFunction::Constructor(index),
                after: Standard::identity(),
            };
            viable.push((sequence, vec![first]));
        }
    }
    for (index, function) in arg.conversion_functions.iter().enumerate() {
        if function.is_explicit && !allow_explicit {
            continue;
        }
        let Some(first) = parameter_sequence(arg, category, &function.params[0], true) else {
            continue;
        };
        let result = (function.result.expect("a conversion function has a result"))();
        if let Some(after) = standard(&result, target) {
            let sequence = Sequence::User {
                function: UserFunction::ConversionFunction(index),
                after,
            };
            viable.push((sequence, vec![first]));
        }
    }
    // [over.match.best]/2.2: in a user-defined conversion, the better second
    // standard conversion to the target.
    let tiebreak = |a: &Sequence, b: &Sequence| match (a, b) {
        (Sequence::User { after: a, .. }, Sequence::User { after: b, .. }) => {
            compare_standard(a, b)
        }
        _ => Ordering::Equal,
    };
    best(&viable, tiebreak).map(|index| viable[index].0)
}

fn compare_standard(a: &Standard, b: &Standard) -> Ordering {
    a.rank
        .cmp(&b.rank)
        // [over.ics.rank]/3.2.1: the identity is a proper subsequence of a
        // qualification conversion.
        .then(a.qualifies.cmp(&b.qualifies))
        // [over.ics.rank]/3.2.3: an rvalue binds better to an rvalue reference.
        .then(b.binds_rvalue_ref.cmp(&a.binds_rvalue_ref))
        // [over.ics.rank]/3.2.6: to a reference to the less cv-qualified type.
        .then(a.binds_to_const.cmp(&b.binds_to_const))
}

// The order of two implicit conversion sequences, Less when a is better
// ([over.ics.rank]); None when they are indistinguishable.
fn compare(a: &Sequence, b: &Sequence) -> Option<Ordering> {
    match (a, b) {
        (Sequence::Standard(a), Sequence::Standard(b)) => Some(compare_standard(a, b)),
        (Sequence::Standard(_), Sequence::User { .. }) => Some(Ordering::Less),
        (Sequence::User { .. }, Sequence::Standard(_)) => Some(Ordering::Greater),
        (
            Sequence::User {
                function: fa,
                after: aa,
            },
            Sequence::User {
                function: fb,
                after: ab,
            },
        ) => (fa == fb).then(|| compare_standard(aa, ab)),
    }
}

// The best viable candidate ([over.match.best]/2): at least as good for every
// argument and better for one, or, when every argument is as good, better by
// tiebreak.
fn best<T>(viable: &[(T, Vec<Sequence>)], tiebreak: impl Fn(&T, &T) -> Ordering) -> Option<usize> {
    let better = |i: usize, j: usize| {
        let mut strictly = false;
        for (a, b) in viable[i].1.iter().zip(&viable[j].1) {
            match compare(a, b) {
                Some(Ordering::Less) => strictly = true,
                Some(Ordering::Equal) => {}
                _ => return false,
            }
        }
        strictly || tiebreak(&viable[i].0, &viable[j].0) == Ordering::Less
    };
    (0..viable.len()).find(|&i| (0..viable.len()).all(|j| i == j || better(i, j)))
}

fn initialize<P: Erased>(target: &Table<P>, to: P, args: &[Arg<P>], is_direct: bool) {
    let sources: Vec<Table<P>> = args.iter().map(|arg| (arg.table)()).collect();
    let is_class = target.arithmetic.is_none();
    // A class object from arguments, or from an object of its class, is
    // constructed by the best constructor ([over.match.ctor]).
    if is_class && (is_direct || sources[0].id == target.id) {
        // The copy and move constructors, which the table holds apart, and the
        // other constructors.
        #[derive(Clone, Copy)]
        enum Constructor {
            Copy,
            Move,
            Listed(usize),
        }
        let mut viable: Vec<(Constructor, Vec<Sequence>)> = Vec::new();
        let declares = |passings: &[Passing]| {
            target.constructors.iter().any(|ctor| {
                ctor.params.len() == 1
                    && passings.contains(&ctor.params[0].passing)
                    && (ctor.params[0].table)().id == target.id
            })
        };
        if args.len() == 1 && sources[0].id == target.id {
            let identity = Standard::identity();
            if !declares(&[Passing::LvalueRef, Passing::ConstLvalueRef]) {
                viable.push((
                    Constructor::Copy,
                    vec![Sequence::Standard(Standard {
                        binds_to_const: args[0].category != Category::ConstLvalue,
                        ..identity
                    })],
                ));
            }
            if args[0].category == Category::Rvalue && !declares(&[Passing::RvalueRef]) {
                viable.push((
                    Constructor::Move,
                    vec![Sequence::Standard(Standard {
                        binds_rvalue_ref: true,
                        ..identity
                    })],
                ));
            }
        }
        for (index, ctor) in target.constructors.iter().enumerate() {
            if ctor.params.len() != args.len() || (ctor.is_explicit && !is_direct) {
                continue;
            }
            let sequences: Option<Vec<Sequence>> = args
                .iter()
                .zip(&sources)
                .zip(&ctor.params)
                .map(|((arg, source), param)| {
                    parameter_sequence(source, arg.category, param, false)
                })
                .collect();
            if let Some(sequences) = sequences {
                viable.push((Constructor::Listed(index), sequences));
            }
        }
        let chosen = best(&viable, |_, _| Ordering::Equal).unwrap_or_else(|| {
            panic!("no unique constructor of {} for the arguments", target.name)
        });
        let (constructor, sequences) = &viable[chosen];
        match constructor {
            Constructor::Copy => (target.copy)(to, args[0].ptr.clone()),
            Constructor::Move => (target.move_from)(to, args[0].ptr.clone()),
            Constructor::Listed(index) => {
                call_with(&target.constructors[*index], to, args, sequences)
            }
        }
        return;
    }
    assert!(
        args.len() == 1,
        "{} is initialized from one value",
        target.name
    );
    let (arg, source) = (&args[0], &sources[0]);
    // A standard conversion, else a user-defined conversion by a converting
    // constructor or a conversion function ([over.match.copy],
    // [over.match.conv]).
    if let Some(standard) = standard(source, target) {
        if standard.converts {
            convert_arithmetic(source, arg.ptr.clone(), target, to);
        } else {
            (target.copy)(to, arg.ptr.clone());
        }
        return;
    }
    let sequence = user_sequence(source, arg.category, target, is_direct)
        .unwrap_or_else(|| panic!("no conversion from {} to {}", source.name, target.name));
    run_user(source, arg, target, to, &sequence);
}

// Calls a constructor with the arguments converted by their sequences, then
// destroys the temporaries the conversions made.
fn call_with<P: Erased>(ctor: &Candidate<P>, to: P, args: &[Arg<P>], sequences: &[Sequence]) {
    let mut temporaries: Vec<(Table<P>, P)> = Vec::new();
    let pointers: Vec<P> = args
        .iter()
        .zip(&ctor.params)
        .zip(sequences)
        .map(|((arg, param), sequence)| {
            let target = (param.table)();
            let source = (arg.table)();
            let converts = match sequence {
                Sequence::Standard(standard) => standard.converts,
                Sequence::User { .. } => true,
            };
            // A reference binds to the argument itself.
            if !converts && param.passing != Passing::Value {
                return arg.ptr.clone();
            }
            let temporary = (target.storage)();
            match sequence {
                Sequence::Standard(standard) if standard.converts => {
                    convert_arithmetic(&source, arg.ptr.clone(), &target, temporary.clone())
                }
                Sequence::Standard(_) if arg.category == Category::Rvalue => {
                    (target.move_from)(temporary.clone(), arg.ptr.clone())
                }
                Sequence::Standard(_) => (target.copy)(temporary.clone(), arg.ptr.clone()),
                Sequence::User { .. } => {
                    run_user(&source, arg, &target, temporary.clone(), sequence)
                }
            }
            temporaries.push((target, temporary.clone()));
            temporary
        })
        .collect();
    (ctor.call)(to, &pointers);
    for (table, temporary) in temporaries {
        (table.release)(temporary);
    }
}

fn run_user<P: Erased>(
    source: &Table<P>,
    arg: &Arg<P>,
    target: &Table<P>,
    to: P,
    sequence: &Sequence,
) {
    let Sequence::User { function, after } = sequence else {
        unreachable!("not a user-defined conversion")
    };
    match function {
        UserFunction::Constructor(index) => {
            let ctor = &target.constructors[*index];
            let first = parameter_sequence(source, arg.category, &ctor.params[0], true)
                .expect("the constructor was viable");
            call_with(ctor, to, std::slice::from_ref(arg), &[first]);
        }
        UserFunction::ConversionFunction(index) => {
            let function = &source.conversion_functions[*index];
            if !after.converts {
                (function.call)(to, std::slice::from_ref(&arg.ptr));
                return;
            }
            let result = (function.result.expect("a conversion function has a result"))();
            let value = (result.storage)();
            (function.call)(value.clone(), std::slice::from_ref(&arg.ptr));
            convert_arithmetic(&result, value.clone(), target, to);
            (result.release)(value);
        }
    }
}

// The value that src points to, as a float and as an integer.
fn read_arithmetic<P: Erased>(from: &Table<P>, src: &P) -> (f64, i128) {
    macro_rules! read {
        ($($ty:ty),*) => {
            $(
                if from.id == TypeId::of::<$ty>() {
                    let value: $ty = Erased::read(src);
                    return (value as f64, value as i128);
                }
            )*
        };
    }
    if from.id == TypeId::of::<bool>() {
        let value: bool = Erased::read(src);
        return (value as u8 as f64, value as i128);
    }
    read!(
        i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, f32, f64
    );
    unreachable!("{} is not an arithmetic type", from.name)
}

// The arithmetic conversion of the value that src points to, written to dst
// ([conv.integral], [conv.fpint], [conv.double], [conv.bool]).
fn convert_arithmetic<P: Erased>(from: &Table<P>, src: P, to: &Table<P>, dst: P) {
    let (float, integer) = read_arithmetic(from, &src);
    let is_float = matches!(from.arithmetic, Some(Arithmetic::Float(_)));
    macro_rules! write {
        ($($ty:ty),*) => {
            $(
                if to.id == TypeId::of::<$ty>() {
                    let value = if is_float { float as $ty } else { integer as $ty };
                    Erased::write::<$ty>(&dst, value);
                    return;
                }
            )*
        };
    }
    if to.id == TypeId::of::<bool>() {
        let value = if is_float { float != 0.0 } else { integer != 0 };
        Erased::write::<bool>(&dst, value);
        return;
    }
    write!(
        i8,
        u8,
        i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, f32, f64
    );
    unreachable!("{} is not an arithmetic type", to.name)
}

macro_rules! arithmetic_conversions {
    ($($ty:ty => $kind:expr),* $(,)?) => {$(
        impl Arithmetical for $ty {}

        impl Conversions for $ty {
            fn table() -> Table<AnyPtr> {
                Table {
                    id: TypeId::of::<$ty>(),
                    name: stringify!($ty),
                    arithmetic: Some($kind),
                    storage: || Ptr::alloc(<$ty>::default()).to_any(),
                    release: |ptr| ptr.downcast::<$ty>().delete(),
                    copy: |dst, src| Erased::write(&dst, Erased::read::<$ty>(&src)),
                    move_from: |dst, src| Erased::write(&dst, Erased::read::<$ty>(&src)),
                    constructors: Vec::new(),
                    conversion_functions: Vec::new(),
                    qualification_of: None,
                }
            }
        }

        impl ConversionsUnsafe for $ty {
            fn table() -> Table<*mut c_void> {
                Table {
                    id: TypeId::of::<$ty>(),
                    name: stringify!($ty),
                    arithmetic: Some($kind),
                    storage: || Box::into_raw(Box::<$ty>::default()).cast(),
                    release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<$ty>()) }),
                    copy: |dst, src| Erased::write(&dst, Erased::read::<$ty>(&src)),
                    move_from: |dst, src| Erased::write(&dst, Erased::read::<$ty>(&src)),
                    constructors: Vec::new(),
                    conversion_functions: Vec::new(),
                    qualification_of: None,
                }
            }
        }
    )*};
}

arithmetic_conversions!(
    bool => Arithmetic::Bool,
    i8 => Arithmetic::Signed(8),
    u8 => Arithmetic::Unsigned(8),
    i16 => Arithmetic::Signed(16),
    u16 => Arithmetic::Unsigned(16),
    i32 => Arithmetic::Signed(32),
    u32 => Arithmetic::Unsigned(32),
    i64 => Arithmetic::Signed(64),
    u64 => Arithmetic::Unsigned(64),
    i128 => Arithmetic::Signed(128),
    u128 => Arithmetic::Unsigned(128),
    isize => Arithmetic::Signed(64),
    usize => Arithmetic::Unsigned(64),
    f32 => Arithmetic::Float(32),
    f64 => Arithmetic::Float(64),
);

impl<T: 'static> Conversions for Ptr<T>
where
    Ptr<T>: ByteRepr + crate::TriviallyCopyable,
{
    fn table() -> Table<AnyPtr> {
        Table {
            id: TypeId::of::<Ptr<T>>(),
            name: "Ptr",
            arithmetic: None,
            storage: || Ptr::alloc(Ptr::<T>::null()).to_any(),
            release: |ptr| ptr.downcast::<Ptr<T>>().delete(),
            copy: |dst, src| {
                dst.downcast::<Ptr<T>>()
                    .write(src.downcast::<Ptr<T>>().read())
            },
            move_from: |dst, src| {
                dst.downcast::<Ptr<T>>()
                    .write(src.downcast::<Ptr<T>>().read())
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

// A vector is copied element by element, each by the copy constructor its
// table names.
impl<T: Conversions + crate::ZeroInitialization> Conversions for Vec<T>
where
    Vec<T>: ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        Table {
            id: TypeId::of::<Vec<T>>(),
            name: "Vec",
            arithmetic: None,
            storage: || Ptr::alloc(Vec::<T>::new()).to_any(),
            release: |ptr| ptr.downcast::<Vec<T>>().delete(),
            copy: |dst, src| {
                let (dst, src) = (dst.downcast::<Vec<T>>(), src.downcast::<Vec<T>>());
                let len = src.with(|elems| elems.len());
                dst.with_mut(|elems| *elems = (0..len).map(|_| T::zero_init()).collect());
                let element = T::table();
                for i in 0..len {
                    (element.copy)(
                        dst.decay().offset(i).to_any(),
                        src.decay().offset(i).to_any(),
                    );
                }
            },
            move_from: |dst, src| {
                let value = src.downcast::<Vec<T>>().with_mut(std::mem::take);
                dst.downcast::<Vec<T>>().with_mut(|elems| *elems = value);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

// A pair is copied member by member.
impl<A, B> Conversions for (crate::rc::Value<A>, crate::rc::Value<B>)
where
    A: Conversions + crate::ZeroInitialization,
    B: Conversions + crate::ZeroInitialization,
    (crate::rc::Value<A>, crate::rc::Value<B>): ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        type Pair<A, B> = (crate::rc::Value<A>, crate::rc::Value<B>);
        fn members<A: ByteRepr + 'static, B: ByteRepr + 'static>(ptr: &AnyPtr) -> (AnyPtr, AnyPtr) {
            use crate::rc::AsPointer;
            ptr.downcast::<Pair<A, B>>()
                .with(|pair| (pair.0.as_pointer().to_any(), pair.1.as_pointer().to_any()))
        }
        Table {
            id: TypeId::of::<Pair<A, B>>(),
            name: "pair",
            arithmetic: None,
            storage: || {
                Ptr::alloc((
                    std::rc::Rc::new(std::cell::RefCell::new(A::zero_init())),
                    std::rc::Rc::new(std::cell::RefCell::new(B::zero_init())),
                ))
                .to_any()
            },
            release: |ptr| ptr.downcast::<Pair<A, B>>().delete(),
            copy: |dst, src| {
                let ((d0, d1), (s0, s1)) = (members::<A, B>(&dst), members::<A, B>(&src));
                (A::table().copy)(d0, s0);
                (B::table().copy)(d1, s1);
            },
            move_from: |dst, src| {
                let ((d0, d1), (s0, s1)) = (members::<A, B>(&dst), members::<A, B>(&src));
                (A::table().move_from)(d0, s0);
                (B::table().move_from)(d1, s1);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

// A unique_ptr moves its object and is not copied.
impl<T: 'static> Conversions for Option<crate::rc::Value<T>>
where
    Option<crate::rc::Value<T>>: ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        type Owner<T> = Option<crate::rc::Value<T>>;
        Table {
            id: TypeId::of::<Owner<T>>(),
            name: "unique_ptr",
            arithmetic: None,
            storage: || Ptr::alloc(Owner::<T>::None).to_any(),
            release: |ptr| ptr.downcast::<Owner<T>>().delete(),
            copy: |_, _| panic!("unique_ptr is not copy constructible"),
            move_from: |dst, src| {
                let value = src.downcast::<Owner<T>>().with_mut(Option::take);
                dst.downcast::<Owner<T>>().with_mut(|owner| *owner = value);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<T: 'static> ConversionsUnsafe for Option<Box<T>> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Option<Box<T>>>(),
            name: "unique_ptr",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(Option::<Box<T>>::None)).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Option<Box<T>>>()) }),
            copy: |_, _| panic!("unique_ptr is not copy constructible"),
            move_from: |dst, src| unsafe {
                dst.cast::<Option<Box<T>>>()
                    .write((*src.cast::<Option<Box<T>>>()).take())
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<T: 'static> ConversionsUnsafe for *mut T {
    fn table() -> Table<*mut c_void> {
        raw_pointer_table::<*mut T>("*mut", None)
    }
}

impl<T: 'static> ConversionsUnsafe for *const T {
    fn table() -> Table<*mut c_void> {
        raw_pointer_table::<*const T>("*const", Some(TypeId::of::<*mut T>()))
    }
}

fn raw_pointer_table<T: Copy + Default + 'static>(
    name: &'static str,
    qualification_of: Option<TypeId>,
) -> Table<*mut c_void> {
    Table {
        id: TypeId::of::<T>(),
        name,
        arithmetic: None,
        storage: || Box::into_raw(Box::<T>::default()).cast(),
        release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<T>()) }),
        copy: |dst, src| unsafe { dst.cast::<T>().write(src.cast::<T>().read()) },
        move_from: |dst, src| unsafe { dst.cast::<T>().write(src.cast::<T>().read()) },
        constructors: Vec::new(),
        conversion_functions: Vec::new(),
        qualification_of,
    }
}

impl<T: ConversionsUnsafe + crate::ZeroInitializationUnsafe> ConversionsUnsafe for Vec<T> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Vec<T>>(),
            name: "Vec",
            arithmetic: None,
            storage: || Box::into_raw(Box::<Vec<T>>::default()).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Vec<T>>()) }),
            copy: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<Vec<T>>(), src.cast::<Vec<T>>());
                let len = (*src).len();
                dst.write((0..len).map(|_| T::zero_init()).collect());
                let element = T::table();
                for i in 0..len {
                    (element.copy)(
                        (*dst).as_mut_ptr().add(i).cast(),
                        (*src).as_mut_ptr().add(i).cast(),
                    );
                }
            },
            move_from: |dst, src| unsafe {
                dst.cast::<Vec<T>>()
                    .write(std::mem::take(&mut *src.cast::<Vec<T>>()))
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<A, B> ConversionsUnsafe for (A, B)
where
    A: ConversionsUnsafe + crate::ZeroInitializationUnsafe,
    B: ConversionsUnsafe + crate::ZeroInitializationUnsafe,
{
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<(A, B)>(),
            name: "pair",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(unsafe { <(A, B)>::zero_init() })).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<(A, B)>()) }),
            copy: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<(A, B)>(), src.cast::<(A, B)>());
                (A::table().copy)((&raw mut (*dst).0).cast(), (&raw mut (*src).0).cast());
                (B::table().copy)((&raw mut (*dst).1).cast(), (&raw mut (*src).1).cast());
            },
            move_from: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<(A, B)>(), src.cast::<(A, B)>());
                (A::table().move_from)((&raw mut (*dst).0).cast(), (&raw mut (*src).0).cast());
                (B::table().move_from)((&raw mut (*dst).1).cast(), (&raw mut (*src).1).cast());
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use crate::rc::{AsPointer, Value};

    fn construct_with<T: Conversions>(to: Ptr<T>, args: &[Arg<AnyPtr>]) {
        initialize(&T::table(), to.to_any(), args, true);
    }

    fn convert_with<T: Conversions>(to: Ptr<T>, arg: Arg<AnyPtr>) {
        initialize(&T::table(), to.to_any(), &[arg], false);
    }

    #[allow(dead_code)]
    unsafe fn construct_with_unsafe<T: ConversionsUnsafe>(to: *mut T, args: &[Arg<*mut c_void>]) {
        initialize(&T::table(), to.cast(), args, true);
    }

    unsafe fn convert_with_unsafe<T: ConversionsUnsafe>(to: *mut T, arg: Arg<*mut c_void>) {
        initialize(&T::table(), to.cast(), &[arg], false);
    }

    fn object<T>(value: T) -> Value<T> {
        Rc::new(RefCell::new(value))
    }

    #[test]
    fn arithmetic_copy_initialization() {
        let from = object(7_i32);
        let to = object(0_i64);
        convert_with(to.as_pointer(), Arg::const_lvalue(from.as_pointer()));
        assert_eq!(*to.borrow(), 7);
        let flag = object(false);
        convert_with(flag.as_pointer(), Arg::rvalue(object(2.5_f64).as_pointer()));
        assert!(*flag.borrow());
    }

    #[derive(Clone, Default)]
    struct Ratio(i32, i32);

    impl ByteRepr for Ratio {}

    // struct Ratio { operator int() const; operator double() const; }
    impl Conversions for Ratio {
        fn table() -> Table<AnyPtr> {
            Table {
                id: TypeId::of::<Ratio>(),
                name: "Ratio",
                arithmetic: None,
                storage: || Ptr::alloc(Ratio::default()).to_any(),
                release: |ptr| ptr.downcast::<Ratio>().delete(),
                copy: |dst, src| {
                    dst.downcast::<Ratio>()
                        .write(src.downcast::<Ratio>().with(Ratio::clone))
                },
                move_from: |dst, src| {
                    dst.downcast::<Ratio>()
                        .write(src.downcast::<Ratio>().with(Ratio::clone))
                },
                constructors: Vec::new(),
                conversion_functions: vec![
                    Candidate {
                        params: vec![Param {
                            table: <Ratio as Conversions>::table,
                            passing: Passing::ConstLvalueRef,
                        }],
                        is_explicit: false,
                        result: Some(<i32 as Conversions>::table),
                        call: |to, args| {
                            let ratio = args[0].downcast::<Ratio>().with(Ratio::clone);
                            to.downcast::<i32>().write(ratio.0 / ratio.1)
                        },
                    },
                    Candidate {
                        params: vec![Param {
                            table: <Ratio as Conversions>::table,
                            passing: Passing::ConstLvalueRef,
                        }],
                        is_explicit: false,
                        result: Some(<f64 as Conversions>::table),
                        call: |to, args| {
                            let ratio = args[0].downcast::<Ratio>().with(Ratio::clone);
                            to.downcast::<f64>()
                                .write(ratio.0 as f64 / ratio.1 as f64 + 0.5)
                        },
                    },
                ],
                qualification_of: None,
            }
        }
    }

    #[derive(Clone, Default)]
    struct Meters(i64);

    impl ByteRepr for Meters {}

    // struct Meters { Meters(long); explicit Meters(double); }
    impl Conversions for Meters {
        fn table() -> Table<AnyPtr> {
            Table {
                id: TypeId::of::<Meters>(),
                name: "Meters",
                arithmetic: None,
                storage: || Ptr::alloc(Meters::default()).to_any(),
                release: |ptr| ptr.downcast::<Meters>().delete(),
                copy: |dst, src| {
                    dst.downcast::<Meters>()
                        .write(src.downcast::<Meters>().with(Meters::clone))
                },
                move_from: |dst, src| {
                    dst.downcast::<Meters>()
                        .write(src.downcast::<Meters>().with(Meters::clone))
                },
                constructors: vec![
                    Candidate {
                        params: vec![Param {
                            table: <i64 as Conversions>::table,
                            passing: Passing::Value,
                        }],
                        is_explicit: false,
                        result: None,
                        call: |to, args| {
                            let value = args[0].downcast::<i64>().read();
                            to.downcast::<Meters>().write(Meters(value))
                        },
                    },
                    Candidate {
                        params: vec![Param {
                            table: <f64 as Conversions>::table,
                            passing: Passing::Value,
                        }],
                        is_explicit: true,
                        result: None,
                        call: |to, args| {
                            let value = args[0].downcast::<f64>().read();
                            to.downcast::<Meters>().write(Meters(value as i64 * 1000))
                        },
                    },
                ],
                conversion_functions: Vec::new(),
                qualification_of: None,
            }
        }
    }

    #[test]
    fn exact_conversion_function_is_chosen() {
        // int i = ratio; picks operator int, whose result needs no conversion.
        let ratio = object(Ratio(9, 2));
        let to = object(0_i32);
        convert_with(to.as_pointer(), Arg::const_lvalue(ratio.as_pointer()));
        assert_eq!(*to.borrow(), 4);
        // double d = ratio; picks operator double.
        let to = object(0.0_f64);
        convert_with(to.as_pointer(), Arg::const_lvalue(ratio.as_pointer()));
        assert_eq!(*to.borrow(), 5.0);
    }

    #[test]
    #[should_panic(expected = "no conversion from Ratio to i64")]
    fn conversions_of_equal_rank_are_ambiguous() {
        // long l = ratio; int -> long and double -> long rank the same.
        let ratio = object(Ratio(9, 2));
        convert_with(
            object(0_i64).as_pointer(),
            Arg::const_lvalue(ratio.as_pointer()),
        );
    }

    #[test]
    fn copy_initialization_skips_explicit_constructors() {
        // Meters m = 2.0; the explicit Meters(double) is not a candidate, so
        // 2.0 converts to long for Meters(long).
        let meters = object(Meters(0));
        convert_with(
            meters.as_pointer(),
            Arg::rvalue(object(2.0_f64).as_pointer()),
        );
        assert_eq!(meters.borrow().0, 2);
        // Meters m(2.0); direct-initialization picks the exact match.
        construct_with(
            meters.as_pointer(),
            &[Arg::rvalue(object(2.0_f64).as_pointer())],
        );
        assert_eq!(meters.borrow().0, 2000);
    }

    #[test]
    fn arithmetic_copy_initialization_unsafe() {
        let mut from = 300_i32;
        let mut to = 0_u8;
        unsafe { convert_with_unsafe(&raw mut to, Arg::const_lvalue_unsafe(&raw const from)) };
        assert_eq!(to, 44);
        let mut pair = (0_i64, 0.0_f64);
        let mut source = (3_i64, 1.5_f64);
        unsafe { convert_with_unsafe(&raw mut pair, Arg::lvalue_unsafe(&raw mut source)) };
        assert_eq!(pair, (3, 1.5));
        from += 1;
        let _ = from;
    }

    #[test]
    fn promotion_ranks_above_conversion() {
        let promote = Standard {
            rank: Rank::Promotion,
            converts: true,
            qualifies: false,
            binds_rvalue_ref: false,
            binds_to_const: false,
        };
        let conversion = Standard {
            rank: Rank::Conversion,
            ..promote
        };
        assert_eq!(compare_standard(&promote, &conversion), Ordering::Less);
        assert!(promotes(Arithmetic::Signed(16), Arithmetic::Signed(32)));
        assert!(!promotes(Arithmetic::Signed(32), Arithmetic::Signed(64)));
    }
}
