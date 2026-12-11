// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;

mod allocator;
mod assign;
mod byte_repr;
mod constructor;
mod conversions;
mod destructor;
mod fn_ptr_arg;
mod goto;
mod initialization;
mod lambda;
mod operators;
mod record;
mod state_machine;
mod switch;
mod temporary;
mod type_traits;
mod va_arg;

//     switch!(match <condition> {
//         <pat> [if <guard>] => { /* body; may contain break or continue */ },
//         ...
//         _ => <body>,
//     });
//
// Desugars to a goto_block! with a synthetic dispatch arm prepended.
//
//     goto_block! {
//         '__dispatch => {
//             match <condition> {
//                 <pat_1> => { __s = 1; continue '__sm; }
//                 ...
//                 _       => break '__sm,
//             }
//         },
//         '__c1 => { /* body_1 with `break` rewritten to `break '__sm` */ },
//         ...
//         '__cN => { /* body_N with same rewrite */ },
//     };
//
// __sm is the inner label used to describe the state machine insinde goto_block. See goto_block!
// for more info.

#[proc_macro]
pub fn switch(input: TokenStream) -> TokenStream {
    switch::expand(input)
}

//     goto_block!({
//         '<label>: { /* body; may contain `break`, `continue`, or goto!('other) */ }
//         ...
//     });
//
// Expands to
//
//     {
//         let mut __user_break:    bool = false; // only if any arm has `break`
//         let mut __user_continue: bool = false; // only if any arm has `continue`
//         let mut __s: u32 = 0;
//         '__sm: loop {
//             match __s {
//                 0u32 => {
//                     /* body_0 with these rewrites (outside nested user loops): */
//                     /*   break;    ->  { __user_break    = true; break '__sm; } */
//                     /*   continue; ->  { __user_continue = true; break '__sm; } */
//                     __s = 1; continue '__sm;
//                 }
//                 ...
//                 (N-1)u32 => { /* body_N-1 with same rewrites */ break '__sm; }
//                 _        => break '__sm, // written only for match exhaustiveness
//             }
//         }
//         if __user_break    { break; }    // only if any arm has `break;`
//         if __user_continue { continue; } // only if any arm has `continue;`
//     }
//
//  __user_break and __user_continue propagate the `break`s and `continue`s outside the goto state
//  machine loop.

#[proc_macro]
pub fn goto_block(input: TokenStream) -> TokenStream {
    goto::expand(input)
}

#[proc_macro]
pub fn lambda(input: TokenStream) -> TokenStream {
    lambda::expand(input, false)
}

#[proc_macro]
pub fn lambda_unsafe(input: TokenStream) -> TokenStream {
    lambda::expand(input, true)
}

//     assign!(a = b);           // a = b;
//     assign!(*p = RvalueRef(b));   // *p = std::move(b);
//
// The C++ operator= of a class, picked by its source. Both
// operands are objects, written as in C++: a variable, or *p for the object
// that the pointer p points to (in the unsafe model, any place). The source is
// evaluated first. The result is the pointer that operator= returns.
// assign_unsafe! is the same in the unsafe model.

#[proc_macro]
pub fn assign(input: TokenStream) -> TokenStream {
    assign::expand(input, false)
}

#[proc_macro]
pub fn assign_unsafe(input: TokenStream) -> TokenStream {
    assign::expand(input, true)
}

//     operators!(
//         S,
//         is_equal = |a, b| { /* bool(a == b) */ },
//         not_equal = |__return, a, b| -> T { /* write a != b to __return */ },
//         is_not_equal = |a, b| { /* bool(a != b) */ },
//         three_way = |a, b| -> std_strong_ordering { /* a <=> b */ },
//         prefix_increment = |a| -> LvalueRef<S> { /* ++a */ },
//         addition = |a, b| -> S { /* a + b */ },
//         ...
//     );
//     operators!(S, U, ...);
//
// Implements the operator traits of libcc2rs for S, with U as the right
// operand of the binary operators if it is given, with the methods that it is
// given. Each method is named after its trait, e.g., less for
// LessThanComparable and prefix_increment for PrefixIncrement. The operands a
// and b of each body are pointers to the objects. A comparison whose result
// is bool is given by its test alone. Each argument is Rust syntax, so that
// rustfmt formats the call. operators_unsafe! is the same in the unsafe model.

#[proc_macro]
pub fn operators(input: TokenStream) -> TokenStream {
    operators::expand(input, false)
}

#[proc_macro]
pub fn operators_unsafe(input: TokenStream) -> TokenStream {
    operators::expand(input, true)
}

//     temporary!(t: T = init);        // let mut t: T = init;
//     temporary!(t, construct);       // { construct; t.as_pointer() }
//     temporary!(t = value);          // { t = value; t.as_pointer() }
//
//     temporary_unsafe!(t, construct);  // { construct; &mut t }
//     temporary_unsafe!(t = value);     // { t = value; &mut t }
//
// A C++ temporary object t. Its storage is declared at the start of the
// full-expression, with a guard that destroys t at the end of the
// full-expression if t was constructed. t is constructed, in
// its storage or by assignment, where C++ evaluates it, which arms the guard.

#[proc_macro]
pub fn temporary(input: TokenStream) -> TokenStream {
    temporary::expand(input, false)
}

#[proc_macro]
pub fn temporary_unsafe(input: TokenStream) -> TokenStream {
    temporary::expand(input, true)
}

#[proc_macro]
pub fn goto(_input: TokenStream) -> TokenStream {
    quote::quote! {
        compile_error!("goto!() can only be used inside goto_block!")
    }
    .into()
}

//     #[derive(ByteRepr)]
//     #[byte_size(16)]
//     pub struct S {
//         #[offset(0)]
//         pub x: i32,
//         #[offset(4)]
//         #[byte_size(12)]
//         pub a: Box<[i32]>,
//         ...
//     }
//
// Implements libcc2rs::ByteRepr for S, laying out each field at the byte
// offset given by its offset attribute (see derive(Record)). The byte_size
// attribute gives the byte size of S in C, and of the fields whose size in C
// differs from the byte_size() of their type (e.g., arrays and pointers).
// Over-aligned structs also give their alignment in C, as #[byte_align(64)].

#[proc_macro_derive(ByteRepr, attributes(offset, byte_size, byte_align))]
pub fn derive_byte_repr(input: TokenStream) -> TokenStream {
    byte_repr::expand(input)
}

#[proc_macro_derive(VaArg)]
pub fn derive_va_arg(input: TokenStream) -> TokenStream {
    va_arg::expand(input)
}

#[proc_macro_derive(FnPtrArg)]
pub fn derive_fn_ptr_arg(input: TokenStream) -> TokenStream {
    fn_ptr_arg::expand(input)
}

//     #[derive(Record)]
//     pub struct S {
//         #[offset(0)]
//         pub x: i32,
//         ...
//     }
//
// Implements libcc2rs::Record for S, which lets pointers to the fields of S
// be created by field_ptr!. The argument of the offset attribute is the byte
// offset of the field in the C layout of S, as a constant expression (e.g.,
// `offset_of!(libc::stat, st_size)`).

#[proc_macro_derive(Record, attributes(offset))]
pub fn derive_record(input: TokenStream) -> TokenStream {
    record::expand(input)
}

//     #[derive(CppRecord)]
//     #[byte_size(8)]
//     pub struct S { ... }
//
// The derives of every translated C++ class: Record, ByteRepr,
// ZeroInitialization and FnPtrArg, with their attributes.

#[proc_macro_derive(CppRecord, attributes(offset, byte_size, byte_align, array_len))]
pub fn derive_cpp_record(input: TokenStream) -> TokenStream {
    let mut impls = record::expand(input.clone());
    impls.extend(byte_repr::expand(input.clone()));
    impls.extend(initialization::expand(input.clone()));
    impls.extend(fn_ptr_arg::expand(input));
    impls
}

// The derives of every translated C++ class or union in the unsafe model:
// ZeroInitializationUnsafe and FnPtrArg.

#[proc_macro_derive(CppRecordUnsafe)]
pub fn derive_cpp_record_unsafe(input: TokenStream) -> TokenStream {
    let mut impls = initialization::expand_unsafe(input.clone());
    impls.extend(fn_ptr_arg::expand(input));
    impls
}

//     #[derive(ZeroInitialization)]
//     pub struct S {
//         pub a: i32,
//         #[array_len(2, 3)]
//         pub b: Box<[Box<[i32]>]>,
//     }
//
// Implements libcc2rs::ZeroInitialization for S, whose zero_init is the
// zero_init of each of its fields. The arguments of the array_len attribute are the lengths of
// the dimensions of a field that is an array, outermost first.

#[proc_macro_derive(ZeroInitialization, attributes(array_len))]
pub fn derive_zero_initialization(input: TokenStream) -> TokenStream {
    initialization::expand(input)
}

//     #[derive(ZeroInitializationUnsafe)]
//     pub struct S { ... }
//
// Implements libcc2rs::ZeroInitializationUnsafe for S, whose zero_init is S
// with all its bytes zero.

#[proc_macro_derive(ZeroInitializationUnsafe)]
pub fn derive_zero_initialization_unsafe(input: TokenStream) -> TokenStream {
    initialization::expand_unsafe(input)
}

#[proc_macro_derive(DefaultConstructible)]
pub fn derive_default_constructible(input: TokenStream) -> TokenStream {
    constructor::expand_default_constructible(input, false)
}

#[proc_macro_derive(DefaultConstructibleUnsafe)]
pub fn derive_default_constructible_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_default_constructible(input, true)
}

#[proc_macro_derive(CopyConstructible)]
pub fn derive_copy_constructible(input: TokenStream) -> TokenStream {
    constructor::expand(input, "copy", false, false)
}

#[proc_macro_derive(TriviallyCopyable)]
pub fn derive_trivially_copyable(input: TokenStream) -> TokenStream {
    constructor::expand_trivially_copyable(input, false)
}

#[proc_macro_derive(TriviallyCopyableUnsafe)]
pub fn derive_trivially_copyable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_trivially_copyable(input, true)
}

#[proc_macro_derive(CopyConstructibleUnsafe)]
pub fn derive_copy_constructible_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand(input, "copy", false, true)
}

#[proc_macro_derive(Copyable)]
pub fn derive_copyable(input: TokenStream) -> TokenStream {
    constructor::expand_copyable(input, false)
}

#[proc_macro_derive(CopyableUnsafe)]
pub fn derive_copyable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_copyable(input, true)
}

#[proc_macro_derive(Movable)]
pub fn derive_movable(input: TokenStream) -> TokenStream {
    constructor::expand_movable(input, false)
}

#[proc_macro_derive(MovableUnsafe)]
pub fn derive_movable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_movable(input, true)
}

#[proc_macro_derive(Swappable)]
pub fn derive_swappable(input: TokenStream) -> TokenStream {
    constructor::expand_swappable(input, false)
}

#[proc_macro_derive(SwappableUnsafe)]
pub fn derive_swappable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_swappable(input, true)
}

#[proc_macro_derive(CopyAssignable)]
pub fn derive_copy_assignable(input: TokenStream) -> TokenStream {
    constructor::expand(input, "copy", true, false)
}

#[proc_macro_derive(CopyAssignableUnsafe)]
pub fn derive_copy_assignable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand(input, "copy", true, true)
}

#[proc_macro_derive(MoveConstructible)]
pub fn derive_move_constructible(input: TokenStream) -> TokenStream {
    constructor::expand(input, "move", false, false)
}

#[proc_macro_derive(MoveConstructibleUnsafe)]
pub fn derive_move_constructible_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand(input, "move", false, true)
}

#[proc_macro_derive(MoveAssignable)]
pub fn derive_move_assignable(input: TokenStream) -> TokenStream {
    constructor::expand(input, "move", true, false)
}

#[proc_macro_derive(MoveAssignableUnsafe)]
pub fn derive_move_assignable_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand(input, "move", true, true)
}

//     #[derive(Memberwise)]
//     #[memberwise(move_constructor, move_assign)]
//     pub struct S { ... }
//
// Implements the C++ defaulted copy and move members of S that are named by the
// memberwise attribute (copy_constructor, move_constructor, copy_assign,
// move_assign), which do the operation on each field, in declaration order.

#[proc_macro_derive(Memberwise, attributes(memberwise))]
pub fn derive_memberwise(input: TokenStream) -> TokenStream {
    constructor::expand_memberwise(input, false)
}

#[proc_macro_derive(MemberwiseUnsafe, attributes(memberwise))]
pub fn derive_memberwise_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_memberwise(input, true)
}

//     #[derive(Destructible)]
//     pub struct S {
//         pub x: X,
//         ...
//     }
//
// Implements the C++ implicit destructor of S, which destroys the fields in
// reverse declaration order.

#[proc_macro_derive(TriviallyDefaultConstructible)]
pub fn derive_trivially_default_constructible(input: TokenStream) -> TokenStream {
    constructor::expand_trivially_default_constructible(input, false)
}

#[proc_macro_derive(TriviallyDefaultConstructibleUnsafe)]
pub fn derive_trivially_default_constructible_unsafe(input: TokenStream) -> TokenStream {
    constructor::expand_trivially_default_constructible(input, true)
}

// A C++ trivial class: TriviallyDefaultConstructible and TriviallyCopyable.

#[proc_macro_derive(Trivial)]
pub fn derive_trivial(input: TokenStream) -> TokenStream {
    let mut impls = constructor::expand_trivially_default_constructible(input.clone(), false);
    impls.extend(constructor::expand_trivially_copyable(input, false));
    impls
}

#[proc_macro_derive(TrivialUnsafe)]
pub fn derive_trivial_unsafe(input: TokenStream) -> TokenStream {
    let mut impls = constructor::expand_trivially_default_constructible(input.clone(), true);
    impls.extend(constructor::expand_trivially_copyable(input, true));
    impls
}

#[proc_macro_derive(DefaultInitializable)]
pub fn derive_default_initializable(input: TokenStream) -> TokenStream {
    let mut impls = constructor::expand_default_constructible(input.clone(), false);
    impls.extend(destructor::expand(input, false));
    impls
}

#[proc_macro_derive(DefaultInitializableUnsafe)]
pub fn derive_default_initializable_unsafe(input: TokenStream) -> TokenStream {
    let mut impls = constructor::expand_default_constructible(input.clone(), true);
    impls.extend(destructor::expand(input, true));
    impls
}

#[proc_macro_derive(Conversions, attributes(conversions, constructor, conversion_function))]
pub fn derive_conversions(input: TokenStream) -> TokenStream {
    conversions::expand(input, false)
}

#[proc_macro_derive(
    ConversionsUnsafe,
    attributes(conversions, constructor, conversion_function)
)]
pub fn derive_conversions_unsafe(input: TokenStream) -> TokenStream {
    conversions::expand(input, true)
}

#[proc_macro_derive(Destructible)]
pub fn derive_destructible(input: TokenStream) -> TokenStream {
    destructor::expand(input, false)
}

#[proc_macro_derive(DestructibleUnsafe)]
pub fn derive_destructible_unsafe(input: TokenStream) -> TokenStream {
    destructor::expand(input, true)
}

#[proc_macro_derive(TriviallyDestructible)]
pub fn derive_trivially_destructible(input: TokenStream) -> TokenStream {
    destructor::expand_trivially_destructible(input, false)
}

#[proc_macro_derive(TriviallyDestructibleUnsafe)]
pub fn derive_trivially_destructible_unsafe(input: TokenStream) -> TokenStream {
    destructor::expand_trivially_destructible(input, true)
}

#[proc_macro_derive(
    TypeTraits,
    attributes(is_nothrow_move_constructible, is_three_way_comparable)
)]
pub fn derive_type_traits(input: TokenStream) -> TokenStream {
    type_traits::expand(input)
}

#[proc_macro_derive(
    Cpp17Allocator,
    attributes(
        value_type,
        size_type,
        difference_type,
        propagate_on_container_copy_assignment,
        propagate_on_container_move_assignment,
        propagate_on_container_swap,
        is_always_equal
    )
)]
pub fn derive_cpp17_allocator(input: TokenStream) -> TokenStream {
    allocator::expand(input, false)
}

#[proc_macro_derive(
    Cpp17AllocatorUnsafe,
    attributes(
        value_type,
        size_type,
        difference_type,
        propagate_on_container_copy_assignment,
        propagate_on_container_move_assignment,
        propagate_on_container_swap,
        is_always_equal
    )
)]
pub fn derive_cpp17_allocator_unsafe(input: TokenStream) -> TokenStream {
    allocator::expand(input, true)
}
