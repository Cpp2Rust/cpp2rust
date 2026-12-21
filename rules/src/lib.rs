// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(warnings)]

pub struct Instantiations;

include!(concat!(env!("OUT_DIR"), "/modules.rs"));
