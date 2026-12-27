// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::iter::Flatten;
use std::path::{Path, PathBuf};

pub enum Model {
    Refcount,
    Unsafe,
}

impl Model {
    pub const ALL: [Model; 2] = [Model::Refcount, Model::Unsafe];

    pub fn src_filename(self) -> &'static str {
        match self {
            Model::Refcount => "tgt_refcount.rs",
            Model::Unsafe => "tgt_unsafe.rs",
        }
    }

    pub fn ir_filename(self) -> &'static str {
        match self {
            Model::Refcount => "ir_refcount.json",
            Model::Unsafe => "ir_unsafe.json",
        }
    }
}

fn validate_consecutive_keys<'a>(
    keys: impl Iterator<Item = &'a String>,
    prefix: char,
    start: usize,
    label: &str,
) {
    let mut indices: Vec<usize> = Vec::new();
    for key in keys {
        assert!(
            key.len() >= 2
                && key.starts_with(prefix)
                && key[1..].chars().all(|c| c.is_ascii_digit()),
            "{label}: invalid name '{key}', expected {prefix}{start}, {prefix}{}, {prefix}{}, ...",
            start + 1,
            start + 2
        );
        indices.push(key[1..].parse().unwrap());
    }
    indices.sort();
    for (i, &idx) in indices.iter().enumerate() {
        assert!(
            idx == i + start,
            "{label}: not consecutive. Got: {:?}",
            indices
                .iter()
                .map(|j| format!("{prefix}{j}"))
                .collect::<Vec<_>>()
        );
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeInfo {
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_refcount_pointer: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_unsafe_pointer: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_reference: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derives: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elems: Option<Elems>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_marker: Option<ReferenceMarker>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_parameter_object: bool,
    /// Whether what a rule passes a `&mut` parameter to takes a pointer to the
    /// object too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub accepts_pointer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Elems {
    pub kind: ElemsKind,
    #[serde(rename = "type")]
    pub ty: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceMarker {
    Lvalue,
    LvalueConst,
    Rvalue,
    RvalueConst,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElemsKind {
    Vec,
    Array,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FnIr {
    pub body: Vec<BodyFragment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generics: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bounds: Vec<Bound>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_statement: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, TypeInfo>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_type: Option<TypeInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_extern: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub returns_place: bool,
}

impl FnIr {
    /// Find the next unvisited placeholder for `param`, mark it visited,
    /// and apply `patch` to it. Searches inside MethodCall bodies
    /// recursively.
    pub fn resolve_next_param(
        &mut self,
        param: &str,
        visited: &mut HashMap<String, usize>,
        patch: impl Fn(&mut PlaceholderInner),
    ) {
        let n = visited.entry(param.to_string()).or_insert(0);
        let nth = std::mem::replace(n, *n + 1);
        resolve_nth_unknown(&mut self.body, param, nth, patch);
    }

    pub fn has_unknowns(&self) -> bool {
        fn check(body: &[BodyFragment]) -> bool {
            body.iter().any(|f| match f {
                BodyFragment::Placeholder { placeholder } => placeholder.access == Access::Unknown,
                BodyFragment::MethodCall { method_call } => {
                    check(&method_call.receiver) || check(&method_call.body)
                }
                BodyFragment::RefExpr { ref_expr } => {
                    check(&ref_expr.setup) || check(&ref_expr.inner)
                }
                BodyFragment::GenericCall { generic_call } => {
                    generic_call.args.iter().any(|arg| check(arg))
                }
                _ => false,
            })
        }
        check(&self.body)
    }

    pub fn validate(&self, name: &str) {
        validate_consecutive_keys(
            self.params
                .as_ref()
                .map(|p| p.keys())
                .into_iter()
                .flatten()
                .filter(|key| *key != "ret"),
            'a',
            0,
            &format!("Rule {name} params"),
        );
        validate_consecutive_keys(
            self.generics.iter(),
            'T',
            1,
            &format!("Rule {name} generics"),
        );
        assert!(
            self.return_type.is_none()
                || !self.params.as_ref().is_some_and(|p| p.contains_key("ret")),
            "Rule {name}: a rule with `ret` returns ()"
        );
        assert!(
            self.is_extern == Some(true) || !self.body.is_empty(),
            "Rule {name}: body must not be empty"
        );
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeIr {
    pub init: Vec<BodyFragment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generics: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bounds: Vec<Bound>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defaulted: Vec<DefaultedType>,
    #[serde(flatten)]
    pub type_info: TypeInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultedType {
    pub generics: Vec<i32>,
    #[serde(rename = "type")]
    pub ty: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BodyFragment {
    Text {
        text: String,
    },
    Placeholder {
        placeholder: PlaceholderInner,
    },
    Generic {
        generic: i32,
    },
    MethodCall {
        method_call: MethodCallInner,
    },
    RefExpr {
        ref_expr: RefExprInner,
    },
    VaArgs {
        va_args: std::marker::PhantomData<()>,
    },
    Ret {
        ret: std::marker::PhantomData<()>,
    },
    GenericCall {
        generic_call: GenericCallInner,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    Borrow,
    BorrowMut,
    Move,
    Take,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceholderInner {
    pub arg: i32,
    pub access: Access,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_index_base: bool,
    /// Whether the rule uses the reference that it takes, e.g., passes it on,
    /// rather than the object.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_ref: bool,
    /// Whether the placeholder is in a loop, a closure or a branch, which may
    /// evaluate it other than once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodCallInner {
    pub receiver: Vec<BodyFragment>,
    pub body: Vec<BodyFragment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefExprInner {
    pub prefix: String,
    /// The statements that only compute the reference, e.g., its index.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<BodyFragment>,
    pub inner: Vec<BodyFragment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericCallInner {
    pub generic: i32,
    pub method: String,
    pub args: Vec<Vec<BodyFragment>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bound {
    #[serde(rename = "self")]
    pub self_type: BoundArg,
    #[serde(rename = "trait")]
    pub trait_name: String,
    pub args: Vec<BoundArg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundArg {
    Generic(u32),
    Tuple(Vec<BoundArg>),
    Path {
        name: String,
        args: Vec<BoundArg>,
    },
    Projection {
        #[serde(rename = "self")]
        self_type: Box<BoundArg>,
        #[serde(rename = "trait")]
        trait_name: String,
        name: String,
    },
    Assoc {
        name: String,
        #[serde(rename = "type")]
        ty: Box<BoundArg>,
    },
    Other(String),
}

// For convenience: match on fragment kind
impl BodyFragment {
    pub fn as_text_mut(&mut self) -> Option<&mut String> {
        match self {
            BodyFragment::Text { text } => Some(text),
            _ => None,
        }
    }
}

/// Find the nth occurrence of `param` in a body fragment list and apply
/// `patch` to it.
fn resolve_nth_unknown(
    body: &mut [BodyFragment],
    param: &str,
    nth: usize,
    patch: impl Fn(&mut PlaceholderInner),
) {
    let mut count = 0;
    fn resolve(
        body: &mut [BodyFragment],
        param: &str,
        nth: usize,
        count: &mut usize,
        patch: &impl Fn(&mut PlaceholderInner),
    ) -> bool {
        for frag in body {
            match frag {
                BodyFragment::Placeholder { placeholder }
                    if placeholder.arg == param[1..].parse().unwrap_or(0) =>
                {
                    if *count == nth {
                        patch(placeholder);
                        return true;
                    }
                    *count += 1;
                }
                BodyFragment::MethodCall { method_call } => {
                    if resolve(&mut method_call.receiver, param, nth, count, patch) {
                        return true;
                    }
                    if resolve(&mut method_call.body, param, nth, count, patch) {
                        return true;
                    }
                }
                BodyFragment::RefExpr { ref_expr } => {
                    if resolve(&mut ref_expr.setup, param, nth, count, patch)
                        || resolve(&mut ref_expr.inner, param, nth, count, patch)
                    {
                        return true;
                    }
                }
                BodyFragment::GenericCall { generic_call } => {
                    for arg in &mut generic_call.args {
                        if resolve(arg, param, nth, count, patch) {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }
    resolve(body, param, nth, &mut count, &patch);
}

// A rule file's IR: mix of function rules (f1, f2, ...) and type rules (t1, t2, ...)
// Both serialize to the same JSON object, but FnIr has "body" while TypeIr has "type"+"init".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RuleIr {
    Fn(FnIr),
    Type(TypeIr),
}

/// Per-file IR: rule name -> FnIr or TypeIr
pub type FileIr = BTreeMap<String, RuleIr>;

/// Per-dir IR
pub struct RulesIR {
    pub dir: PathBuf,
    pub refcount_ir: Option<FileIr>,
    pub unsafe_ir: Option<FileIr>,
}

impl<'a> IntoIterator for &'a RulesIR {
    type Item = (Model, &'a FileIr);
    type IntoIter = Flatten<std::array::IntoIter<Option<Self::Item>, 2>>;

    fn into_iter(self) -> Self::IntoIter {
        [
            self.refcount_ir.as_ref().map(|ir| (Model::Refcount, ir)),
            self.unsafe_ir.as_ref().map(|ir| (Model::Unsafe, ir)),
        ]
        .into_iter()
        .flatten()
    }
}

impl RulesIR {
    pub fn write_ir(&self, out_dir: &Path) {
        for (model, file_ir) in self {
            let json_path = out_dir.join(model.ir_filename());
            let json = serde_json::to_string_pretty(file_ir).unwrap();
            std::fs::write(&json_path, format!("{json}\n")).unwrap();
            println!("{}", json_path.display());
        }
    }

    pub fn get_mut(&mut self, file: &str) -> Option<&mut FileIr> {
        if file.ends_with(Model::Refcount.src_filename()) {
            self.refcount_ir.as_mut()
        } else if file.ends_with(Model::Unsafe.src_filename()) {
            self.unsafe_ir.as_mut()
        } else {
            None
        }
    }
}
