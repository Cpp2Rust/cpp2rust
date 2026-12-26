// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ByteRepr;

impl ByteRepr for std::rc::Rc<dyn std::any::Any> {}

// TODO: destroy the contained object; this destructor does nothing.
impl crate::Destructible for Option<std::rc::Rc<dyn std::any::Any>> {
    fn destroy(_this: crate::LvalueRef<Self>) {}
}

impl crate::IsNothrowMoveConstructible for Option<std::rc::Rc<dyn std::any::Any>> {
    type Type = crate::TrueType;
}

impl crate::IsCopyConstructible for Option<std::rc::Rc<dyn std::any::Any>> {
    type Type = crate::TrueType;
}

impl crate::Decay for Option<std::rc::Rc<dyn std::any::Any>> {
    type Type = Self;
}

impl crate::IsNothrowMoveConstructible for Option<Box<dyn std::any::Any>> {
    type Type = crate::TrueType;
}

impl crate::IsCopyConstructible for Option<Box<dyn std::any::Any>> {
    type Type = crate::TrueType;
}

impl crate::Decay for Option<Box<dyn std::any::Any>> {
    type Type = Self;
}
