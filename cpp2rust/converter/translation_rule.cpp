// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/translation_rule.h"

#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringSwitch.h>
#include <llvm/Support/JSON.h>

#include <algorithm>
#include <string>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/rules/registry.h"
#include "logging.h"

namespace cpp2rust::TranslationRule {

namespace {

bool ContainsTemporary(const clang::Stmt *stmt) {
  if (!stmt || clang::isa<clang::LambdaExpr>(stmt)) {
    return false;
  }
  if (clang::isa<clang::MaterializeTemporaryExpr>(stmt)) {
    return true;
  }
  return llvm::any_of(stmt->children(), ContainsTemporary);
}

TypeInfo ParseTypeInfoJSON(const llvm::json::Object &obj) {
  TypeInfo info;
  if (auto ty = obj.getString("type"))
    info.type = ty->str();
  if (auto cpp_type = obj.getString("cpp_type"))
    info.cpp_type = cpp_type->str();
  if (auto v = obj.getBoolean("is_refcount_pointer"))
    info.is_refcount_pointer = *v;
  if (auto v = obj.getBoolean("is_unsafe_pointer"))
    info.is_unsafe_pointer = *v;
  if (auto v = obj.getBoolean("is_reference"))
    info.is_reference = *v;
  if (auto v = obj.getInteger("generic"))
    info.generic = *v;
  if (auto v = obj.getBoolean("is_parameter_object"))
    info.is_parameter_object = *v;
  if (auto marker = obj.getString("reference_marker")) {
    info.reference_marker =
        llvm::StringSwitch<std::optional<ReferenceMarker>>(*marker)
            .Case("lvalue", ReferenceMarker::kLvalue)
            .Case("lvalue_const", ReferenceMarker::kLvalueConst)
            .Case("rvalue", ReferenceMarker::kRvalue)
            .Case("rvalue_const", ReferenceMarker::kRvalueConst)
            .Default(std::nullopt);
    assert(info.reference_marker);
  }
  assert(!(info.is_refcount_pointer && info.is_unsafe_pointer));
  if (auto *arr = obj.getArray("derives")) {
    for (const auto &elem : *arr) {
      if (auto s = elem.getAsString())
        info.derives.emplace_back(s->str());
    }
  }
  if (auto *elems = obj.getObject("elems")) {
    auto kind = elems->getString("kind");
    auto type = elems->getString("type");
    assert(kind && type);
    assert(*kind == "vec" || *kind == "array");
    info.elems = Elems{*kind == "vec" ? ElemsKind::kVec : ElemsKind::kArray,
                       type->str()};
  }
  return info;
}

Access ParseAccessJSON(llvm::StringRef value) {
  if (value == "borrow") {
    return Access::kBorrow;
  } else if (value == "borrow_mut") {
    return Access::kBorrowMut;
  } else if (value == "move") {
    return Access::kMove;
  } else if (value == "take") {
    return Access::kTake;
  } else {
    llvm::errs() << "Invalid access value: " << value << '\n';
    assert(0);
    return Access::kBorrow;
  }
}

PlaceholderFragment
ParsePlaceholderFragmentJSON(const llvm::json::Object &obj) {
  auto access = obj.getString("access");
  return {
      (unsigned)*obj.getInteger("arg"),
      ParseAccessJSON(*access),
      obj.getBoolean("is_index_base").value_or(false),
      obj.getBoolean("conditional").value_or(false),
  };
}

std::vector<BodyFragment> ParseBodyFragmentsJSON(const llvm::json::Array &arr);

MethodCallFragment ParseMethodCallFragmentJSON(const llvm::json::Object &obj) {
  MethodCallFragment mc;
  if (auto *receiver = obj.getArray("receiver")) {
    mc.receiver = ParseBodyFragmentsJSON(*receiver);
  }
  if (auto *body = obj.getArray("body")) {
    mc.body = ParseBodyFragmentsJSON(*body);
  }
  return mc;
}

GenericCallFragment
ParseGenericCallFragmentJSON(const llvm::json::Object &obj) {
  GenericCallFragment call;
  call.generic = obj.getInteger("generic").value_or(0);
  call.method = obj.getString("method").value_or("").str();
  if (auto *args = obj.getArray("args")) {
    for (auto &arg : *args) {
      if (auto *fragments = arg.getAsArray()) {
        call.args.push_back(ParseBodyFragmentsJSON(*fragments));
      }
    }
  }
  return call;
}

RefExprFragment ParseRefExprFragmentJSON(const llvm::json::Object &obj) {
  RefExprFragment re;
  re.prefix = obj.getString("prefix").value_or("").str();
  if (auto *setup = obj.getArray("setup")) {
    re.setup = ParseBodyFragmentsJSON(*setup);
  }
  if (auto *inner = obj.getArray("inner")) {
    re.inner = ParseBodyFragmentsJSON(*inner);
  }
  return re;
}

BoundArg ParseBoundArgJSON(const llvm::json::Value &value) {
  auto *obj = value.getAsObject();
  assert(obj && obj->size() == 1 && "a bound argument has one kind");
  auto &[key, val] = *obj->begin();
  BoundArg arg;
  auto parse_all = [&](const llvm::json::Array &arr) {
    for (auto &elem : arr) {
      arg.args.push_back(ParseBoundArgJSON(elem));
    }
  };
  if (key == "generic") {
    arg.kind = BoundArg::Kind::kGeneric;
    arg.generic = *val.getAsUINT64();
  } else if (key == "tuple") {
    arg.kind = BoundArg::Kind::kTuple;
    parse_all(*val.getAsArray());
  } else if (key == "path") {
    arg.kind = BoundArg::Kind::kPath;
    arg.name = val.getAsObject()->getString("name")->str();
    parse_all(*val.getAsObject()->getArray("args"));
  } else if (key == "projection") {
    arg.kind = BoundArg::Kind::kProjection;
    auto *projection = val.getAsObject();
    arg.name = projection->getString("name")->str();
    arg.trait_name = projection->getString("trait")->str();
    arg.args.push_back(ParseBoundArgJSON(*projection->get("self")));
  } else if (key == "assoc") {
    arg.kind = BoundArg::Kind::kAssoc;
    auto *assoc = val.getAsObject();
    arg.name = assoc->getString("name")->str();
    arg.args.push_back(ParseBoundArgJSON(*assoc->get("type")));
  } else {
    assert(key == "other");
    arg.kind = BoundArg::Kind::kOther;
    arg.name = val.getAsString()->str();
  }
  return arg;
}

std::vector<BodyFragment> ParseBodyFragmentsJSON(const llvm::json::Array &arr) {
  std::vector<BodyFragment> result;
  for (auto &frag : arr) {
    auto *frag_obj = frag.getAsObject();
    if (!frag_obj)
      continue;
    if (auto str = frag_obj->getString("text")) {
      result.push_back(TextFragment{str->str()});
    } else if (auto n = frag_obj->getInteger("generic")) {
      result.push_back(GenericFragment{(unsigned)*n});
    } else if (auto *ph = frag_obj->getObject("placeholder")) {
      result.push_back(ParsePlaceholderFragmentJSON(*ph));
    } else if (auto *mc = frag_obj->getObject("method_call")) {
      result.push_back(std::make_unique<MethodCallFragment>(
          ParseMethodCallFragmentJSON(*mc)));
    } else if (auto *re = frag_obj->getObject("ref_expr")) {
      result.push_back(
          std::make_unique<RefExprFragment>(ParseRefExprFragmentJSON(*re)));
    } else if (auto *call = frag_obj->getObject("generic_call")) {
      result.push_back(std::make_unique<GenericCallFragment>(
          ParseGenericCallFragmentJSON(*call)));
    } else if (frag_obj->get("va_args")) {
      result.push_back(VaArgsFragment{});
    } else if (frag_obj->get("ret")) {
      result.push_back(RetFragment{});
    } else if (frag_obj->get("init")) {
      result.push_back(
          InitFragment{frag_obj->getBoolean("conditional").value_or(false)});
    }
  }
  return result;
}

void BodyFragmentDump(const BodyFragment &frag) {
  std::visit(
      [](const auto &f) {
        if constexpr (requires { f->dump(); }) {
          f->dump();
        } else {
          f.dump();
        }
      },
      frag);
}

} // namespace

std::string_view GetBindMethod(ReferenceMarker marker) {
  switch (marker) {
  case ReferenceMarker::kLvalue:
    return "bind_lvalue";
  case ReferenceMarker::kLvalueConst:
    return "bind_lvalue_const";
  case ReferenceMarker::kRvalue:
    return "bind_rvalue";
  case ReferenceMarker::kRvalueConst:
    return "bind_rvalue_const";
  }
  llvm_unreachable("unknown reference marker");
}

bool AnyFragment(llvm::ArrayRef<BodyFragment> body,
                 llvm::function_ref<bool(const BodyFragment &)> pred) {
  return std::any_of(body.begin(), body.end(), [&](const BodyFragment &frag) {
    if (pred(frag)) {
      return true;
    }
    if (auto *mc = std::get_if<std::unique_ptr<MethodCallFragment>>(&frag)) {
      return AnyFragment((*mc)->receiver, pred) ||
             AnyFragment((*mc)->body, pred);
    }
    if (auto *re = std::get_if<std::unique_ptr<RefExprFragment>>(&frag)) {
      return AnyFragment((*re)->setup, pred) || AnyFragment((*re)->inner, pred);
    }
    if (auto *call = std::get_if<std::unique_ptr<GenericCallFragment>>(&frag)) {
      return llvm::any_of((*call)->args, [&](const auto &arg) {
        return AnyFragment(arg, pred);
      });
    }
    return false;
  });
}

void TextFragment::dump() const { log() << "  text: \"" << text << "\"\n"; }

void VaArgsFragment::dump() const { log() << "  va_args\n"; }

void InitFragment::dump() const { log() << "  init\n"; }

void RetFragment::dump() const { log() << "  ret\n"; }

void PlaceholderFragment::dump() const {
  log() << "  placeholder: " << n;
  switch (access) {
  case Access::kBorrow:
    log() << " (borrow)\n";
    break;
  case Access::kBorrowMut:
    log() << " (borrow_mut)\n";
    break;
  case Access::kMove:
    log() << " (move)\n";
    break;
  case Access::kTake:
    log() << " (take)\n";
    break;
  }
}

const PlaceholderFragment *MethodCallFragment::getReceiverPlaceholder() const {
  for (auto &frag : receiver) {
    if (auto *ph = std::get_if<PlaceholderFragment>(&frag)) {
      return ph;
    }
  }
  return nullptr;
}

void MethodCallFragment::dump() const {
  log() << "  method_call:\n"
           "    receiver:\n";
  for (const auto &frag : receiver) {
    BodyFragmentDump(frag);
  }
  log() << "    body:\n";
  for (const auto &frag : body) {
    BodyFragmentDump(frag);
  }
}

void ExprRule::dump() const {
  unsigned i = 0;
  for (auto &info : params) {
    log() << "  param a" << i++ << ": ";
    info.dump();
    log() << '\n';
  }
  if (!return_type.type.empty()) {
    log() << "  return: ";
    return_type.dump();
    log() << '\n';
  }
  i = 0;
  for (auto &bounds : generics) {
    log() << "  generic T" << ++i << ':';
    for (auto &b : bounds) {
      log() << ' ' << b.trait_name;
      for (unsigned arg : b.args) {
        log() << " T" << arg;
      }
    }
    log() << '\n';
  }
  for (const auto &frag : body) {
    BodyFragmentDump(frag);
  }
}

bool ExprRule::alwaysConstructsInit() const {
  return AnyFragment(body, [](const BodyFragment &frag) {
    auto *init = std::get_if<InitFragment>(&frag);
    return init && !init->conditional;
  });
}

unsigned ExprRule::initCopies() const {
  unsigned copies = 0;
  AnyFragment(body, [&](const BodyFragment &frag) {
    copies += std::holds_alternative<InitFragment>(frag);
    return false;
  });
  return copies;
}

bool ExprRule::usesInit() const {
  return AnyFragment(body, [](const BodyFragment &frag) {
    return std::holds_alternative<InitFragment>(frag);
  });
}

bool ExprRule::usesRet() const {
  return AnyFragment(body, [](const BodyFragment &frag) {
    return std::holds_alternative<RetFragment>(frag);
  });
}

const std::vector<BodyFragment> *ExprRule::refExprOperand() const {
  if (body.empty()) {
    return nullptr;
  }
  auto *re = std::get_if<std::unique_ptr<RefExprFragment>>(&body.back());
  return re ? &(*re)->inner : nullptr;
}

llvm::ArrayRef<BodyFragment> ExprRule::refExprEffect() const {
  if (!refExprOperand()) {
    return {};
  }
  return llvm::ArrayRef(body).drop_back();
}

llvm::ArrayRef<BodyFragment> ExprRule::refExprSetup() const {
  if (!refExprOperand()) {
    return {};
  }
  return std::get<std::unique_ptr<RefExprFragment>>(body.back())->setup;
}

bool ExprRule::refExprDiscardable() const {
  return refExprBase() && !refExprEffect().empty() &&
         !AnyFragment(llvm::ArrayRef(*refExprOperand()).drop_front(),
                      [](const BodyFragment &frag) {
                        return std::holds_alternative<PlaceholderFragment>(
                            frag);
                      });
}

const PlaceholderFragment *ExprRule::refExprBase() const {
  auto *operand = refExprOperand();
  if (!operand || operand->empty()) {
    return nullptr;
  }
  auto *ph = std::get_if<PlaceholderFragment>(&operand->front());
  if (!ph || operand->size() == 1) {
    return ph;
  }
  auto *open = std::get_if<TextFragment>(&(*operand)[1]);
  auto *close = std::get_if<TextFragment>(&operand->back());
  return open && close && open->text.starts_with('[') &&
                 close->text.ends_with(']')
             ? ph
             : nullptr;
}

std::vector<bool> ExprRule::argsToBind(clang::ASTContext &ctx,
                                       const clang::Expr *expr,
                                       llvm::ArrayRef<clang::Expr *> args,
                                       bool temporaries_in_place) const {
  // The number of evaluations of each argument, two standing for any other
  // than one, the position of the first, and the number of placeholders.
  std::vector<unsigned> uses(args.size()), first(args.size()),
      copies(args.size());
  unsigned position = 0;
  AnyFragment(body, [&](const BodyFragment &frag) {
    if (auto *ph = std::get_if<PlaceholderFragment>(&frag)) {
      if (uses[ph->n]++ == 0) {
        first[ph->n] = position;
      }
      ++copies[ph->n];
      if (ph->conditional) {
        ++uses[ph->n];
      }
      ++position;
    } else if (auto *init = std::get_if<InitFragment>(&frag)) {
      // init constructs from the trailing arguments at this position, but
      // their evaluation belongs to the call even when construction is skipped.
      for (size_t i = params.size(); i < args.size(); ++i) {
        if (uses[i]++ == 0) {
          first[i] = position;
        }
        if (init->conditional) {
          ++uses[i];
        }
        ++position;
      }
    }
    return false;
  });
  // The right operand of an assignment is evaluated before the left one.
  auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
  bool right_to_left = op && op->isAssignmentOp();
  std::vector<bool> bind(args.size());
  bool bind_rest = false;
  bool bind_before_unused = false;
  unsigned next_first = position;
  bool init_args = usesInit();
  auto num_args =
      init_args ? args.size() : std::min(args.size(), params.size());
  for (auto k = num_args; k-- > 0;) {
    auto i = right_to_left ? num_args - 1 - k : k;
    auto *arg = args[i];
    // A bit-field can't be referred to.
    if (arg->refersToBitField()) {
      continue;
    }
    if (arg->HasSideEffects(ctx)) {
      if (uses[i] == 0) {
        // A constexpr constructor need not have runtime side effects.
        clang::Expr::EvalResult result;
        if (!arg->isValueDependent() && arg->EvaluateAsRValue(result, ctx) &&
            !result.HasSideEffects && !result.HasUndefinedBehavior) {
          continue;
        }
        // Match Clang's folding of constant builtins, which can ignore an
        // unused operand. Evaluate in runtime, not constant, context.
        auto *call = clang::dyn_cast<clang::CallExpr>(expr);
        clang::Expr::EvalResult call_result;
        if (call && call->getBuiltinCallee() && call->isPRValue() &&
            !call->isValueDependent() &&
            call->EvaluateAsRValue(call_result, ctx) &&
            !call_result.HasSideEffects &&
            (call_result.Val.isInt() || call_result.Val.isFloat())) {
          continue;
        }
      }
      bind_before_unused |= uses[i] == 0;
      // A temporary that a reference parameter is bound to would be
      // materialized before the call, out of order.
      bind_rest |= uses[i] != 1 ||
                   (i < params.size() && !temporaries_in_place &&
                    takesTemporaryAddress(ctx, expr, i, arg)) ||
                   (uses[i] == 1 && first[i] > next_first);
      bind[i] = bind_rest;
      if (uses[i] == 1) {
        next_first = std::min(next_first, first[i]);
      }
    } else if (uses[i] > 1 && ContainsTemporary(arg)) {
      bind[i] = true;
    } else if (bind_before_unused && uses[i] != 0) {
      // Capture earlier values and places before an omitted operand changes
      // what they would read or select.
      bind[i] = true;
    } else if (uses[i] > 1 && arg->isPRValue() && !arg->isEvaluatable(ctx) &&
               !clang::isa<clang::DeclRefExpr>(arg->IgnoreParenLValueCasts())) {
      // A value computed from others is not computed again, nor before the
      // side effects of the previous arguments.
      bind[i] = bind_rest = true;
    } else if (copies[i] > 1 &&
               clang::isa<clang::StringLiteral>(arg->IgnoreParens())) {
      // A string literal is one object, but each of its translations is a
      // new array.
      bind[i] = true;
    }
  }
  return bind;
}

bool ExprRule::isFlatExpression() const {
  return !AnyFragment(body, [](const BodyFragment &frag) {
    auto *text = std::get_if<TextFragment>(&frag);
    return text && text->text.find_first_of("{};") != std::string::npos;
  });
}

bool ExprRule::takesAddress(clang::ASTContext &ctx, const clang::Expr *expr,
                            unsigned i, const clang::Expr *arg) const {
  // An init pack forwards references to its arguments, not their values.
  if (i >= params.size()) {
    return usesInit();
  }
  if (!RuleRegistry::ParamIsPointer(ctx, expr, i)) {
    return false;
  }
  if (arg->getType()->isPointerType()) {
    return !RuleRegistry::ParamTakesPointerValue(expr, i);
  }
  return RuleRegistry::ParamIsPointer(ctx, expr, i) &&
         !arg->getType()->isPointerType() &&
         !RuleRegistry::MapsToPointer(ctx, arg->getType());
}

bool ExprRule::takesTemporaryAddress(clang::ASTContext &ctx,
                                     const clang::Expr *expr, unsigned i,
                                     const clang::Expr *arg) const {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  unsigned receiver = call && HasReceiver(const_cast<clang::CallExpr *>(call));
  return call && i >= receiver && takesAddress(ctx, expr, i, arg) &&
         GetRefBindingTempType(ctx, call, i - receiver).has_value();
}

void RefExprFragment::dump() const {
  log() << "  ref_expr: " << prefix << '\n';
  for (auto &frag : setup) {
    BodyFragmentDump(frag);
  }
  for (auto &frag : inner) {
    BodyFragmentDump(frag);
  }
}

void GenericCallFragment::dump() const {
  log() << "  generic_call: T" << generic << "::" << method << '\n';
  for (auto &arg : args) {
    for (auto &frag : arg) {
      BodyFragmentDump(frag);
    }
  }
}

void GenericFragment::dump() const { log() << "  generic: " << n << '\n'; }

void TypeInfo::dump() const {
  log() << type;
  if (is_refcount_pointer)
    log() << " [rc_ptr]";
  if (is_unsafe_pointer)
    log() << " [unsafe_ptr]";
  if (elems)
    log() << " [elems " << elems->type << ']';
  if (reference_marker)
    log() << " [" << GetBindMethod(*reference_marker) << ']';
  if (is_parameter_object)
    log() << " [parameter_object]";
  for (const auto &d : derives)
    log() << " +" << d;
}

void TypeRule::dump() const {
  log() << "Rust type: ";
  type_info.dump();
  log() << '\n';
  if (!initializer.empty()) {
    log() << "  init:\n";
    for (auto &frag : initializer) {
      BodyFragmentDump(frag);
    }
  }
}

static std::vector<std::vector<Bound>>
ParseGenericsJSON(const llvm::json::Object &obj) {
  std::vector<std::vector<Bound>> all;
  if (auto *generics = obj.getObject("generics")) {
    for (auto &[key, val] : *generics) {
      auto *arr = val.getAsArray();
      if (!arr) {
        continue;
      }
      std::vector<Bound> bounds;
      for (auto &b : *arr) {
        auto *bound = b.getAsObject();
        if (!bound) {
          continue;
        }
        Bound parsed;
        parsed.trait_name = bound->getString("trait").value_or("").str();
        if (auto *args = bound->getArray("args")) {
          for (auto &arg : *args) {
            parsed.types.push_back(ParseBoundArgJSON(arg));
            if (parsed.types.back().kind == BoundArg::Kind::kGeneric) {
              parsed.args.push_back(parsed.types.back().generic);
            }
          }
        }
        bounds.push_back(std::move(parsed));
      }
      size_t id = atoi(llvm::StringRef(key).data() + 1) - 1; // starts in T1
      all.resize(std::max(all.size(), id + 1));
      all[id] = std::move(bounds);
    }
  }
  return all;
}

ExprRule ParseExprRuleJSON(const llvm::json::Object &obj) {
  ExprRule ir;

  if (auto *params = obj.getObject("params")) {
    for (auto &[key, val] : *params) {
      if (auto *param_obj = val.getAsObject()) {
        if (key == "init") {
          ir.init = ParseTypeInfoJSON(*param_obj);
          continue;
        }
        if (key == "ret") {
          ir.ret = ParseTypeInfoJSON(*param_obj);
          continue;
        }
        size_t id = atoi(llvm::StringRef(key).data() + 1);
        ir.params.resize(std::max(ir.params.size(), id + 1));
        ir.params[id] = ParseTypeInfoJSON(*param_obj);
      }
    }
  }

  if (auto *rt = obj.getObject("return_type")) {
    ir.return_type = ParseTypeInfoJSON(*rt);
  }

  if (auto ms = obj.getBoolean("multi_statement")) {
    ir.multi_statement = *ms;
  }

  if (auto v = obj.getBoolean("is_extern")) {
    ir.is_extern = *v;
  }

  if (auto v = obj.getBoolean("returns_place")) {
    ir.returns_place = *v;
  }

  ir.generics = ParseGenericsJSON(obj);

  if (auto *body = obj.getArray("body")) {
    ir.body = ParseBodyFragmentsJSON(*body);
  }

  return ir;
}

TypeRule ParseTypeRuleJSON(const llvm::json::Object &obj) {
  TypeRule rule;
  if (auto *init = obj.getArray("init"))
    rule.initializer = ParseBodyFragmentsJSON(*init);
  if (auto generic = obj.getInteger("generic"))
    rule.generic = *generic;
  rule.generics = ParseGenericsJSON(obj);
  rule.type_info = ParseTypeInfoJSON(obj);
  if (auto *defaulted = obj.getArray("defaulted")) {
    for (const auto &elem : *defaulted) {
      auto *object = elem.getAsObject();
      assert(object);
      DefaultedType type;
      for (const auto &generic : *object->getArray("generics")) {
        type.generics.push_back(*generic.getAsInteger());
      }
      type.type = object->getString("type")->str();
      rule.defaulted.push_back(std::move(type));
    }
  }
  return rule;
}

} // namespace cpp2rust::TranslationRule
