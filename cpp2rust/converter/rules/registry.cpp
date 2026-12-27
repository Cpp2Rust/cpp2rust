// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/rules/registry.h"

#include <clang/AST/Attr.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Sema/Sema.h>
#include <clang/Sema/Template.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringExtras.h>

#include <algorithm>
#include <cstdlib>
#include <filesystem>
#include <format>
#include <functional>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <variant>

#include "converter/converter_lib.h"
#include "converter/rules/decls.h"
#include "converter/rules/expr_matcher.h"
#include "converter/rules/rule_keys.h"
#include "converter/rules/rules_loader.h"
#include "converter/rules/type_matcher.h"

namespace cpp2rust::RuleRegistry {

namespace {

Model model_ = Model::kUnsafe;
clang::Sema *sema_ = nullptr;

std::unordered_multimap<RuleKeys::ExprKey, ExprRuleDecl> exprs_;
std::unordered_multimap<RuleKeys::TypeKey, TypeRuleDecl> types_;

const llvm::json::Object *findRule(Model model, const std::string &dir,
                                   const std::string &name) {
  static std::unordered_map<std::string, llvm::json::Object> indexes;
  auto path =
      std::filesystem::path(RULES_IR_DIR) / dir /
      (model == Model::kRefCount ? "ir_refcount.json" : "ir_unsafe.json");
  auto [it, inserted] = indexes.try_emplace(path.string());
  if (inserted && std::filesystem::exists(path)) {
    it->second = RulesLoader::ReadIndex(path);
  }
  return it->second.getObject(name);
}

bool pointsToUserType(clang::QualType type) {
  if (!type->isPointerType()) {
    return false;
  }
  auto tag = type->getPointeeType()->getAsTagDecl();
  return tag && IsUserDefinedDecl(tag);
}

bool isRuleName(llvm::StringRef name) {
  return name.size() > 1 && (name[0] == 'f' || name[0] == 't') &&
         llvm::all_of(name.drop_front(), llvm::isDigit);
}

void collectGenerics(const std::vector<TranslationRule::BodyFragment> &body,
                     std::unordered_set<unsigned> &used) {
  TranslationRule::AnyFragment(body, [&](const TranslationRule::BodyFragment
                                             &fragment) {
    if (auto generic =
            std::get_if<TranslationRule::GenericFragment>(&fragment)) {
      used.insert(generic->n);
    }
    if (auto call =
            std::get_if<std::unique_ptr<TranslationRule::GenericCallFragment>>(
                &fragment)) {
      used.insert((*call)->generic);
    }
    return false;
  });
}

void collectGenerics(llvm::StringRef type, std::unordered_set<unsigned> &used) {
  auto is_ident = [](char c) { return llvm::isAlnum(c) || c == '_'; };
  for (size_t i = 0; i < type.size(); ++i) {
    if (type[i] != 'T' || (i > 0 && is_ident(type[i - 1]))) {
      continue;
    }
    size_t end = i + 1;
    while (end < type.size() && llvm::isDigit(type[end])) {
      ++end;
    }
    unsigned n = 0;
    if (end > i + 1 && (end == type.size() || !is_ident(type[end])) &&
        !type.slice(i + 1, end).getAsInteger(10, n)) {
      used.insert(n);
    }
    i = end - 1;
  }
}

bool isBoundArgument(const TranslationRule::ExprRule &rule, unsigned n) {
  return llvm::any_of(rule.bounds, [&](const TranslationRule::Bound &bound) {
    return bound.self.kind == TranslationRule::BoundArg::Kind::kGeneric &&
           llvm::is_contained(bound.args, n);
  });
}

unsigned iteratorOverGeneric(const TranslationRule::ExprRule &rule,
                             unsigned n) {
  for (const auto &bound : rule.bounds) {
    llvm::StringRef trait = bound.trait_name;
    if (bound.self.kind == TranslationRule::BoundArg::Kind::kGeneric &&
        (trait.ends_with("Iterator") || trait == "CppArray") &&
        llvm::is_contained(bound.args, n)) {
      return bound.self.generic;
    }
  }
  return 0;
}

void checkGenerics(const std::string &dir, const std::string &name,
                   const clang::FunctionDecl *decl,
                   const TranslationRule::ExprRule &rule) {
  std::unordered_set<std::string> declared;
  if (auto tmpl = decl->getDescribedFunctionTemplate()) {
    for (auto param : *tmpl->getTemplateParameters()) {
      declared.insert(param->getName().str());
    }
  }
  std::unordered_set<unsigned> used;
  collectGenerics(rule.body, used);
  collectGenerics(rule.return_type.type, used);
  for (const auto &param : rule.params) {
    collectGenerics(param.type, used);
  }
  collectGenerics(rule.ret.type, used);
  for (unsigned i : used) {
    if (!declared.contains(std::format("T{}", i)) &&
        !isBoundArgument(rule, i) &&
        llvm::none_of(rule.params,
                      [&](const auto &param) { return param.generic == i; })) {
      llvm::errs() << dir << "::" << name << ": generic T" << i
                   << " used by the target but missing from src\n";
      llvm::report_fatal_error("Absent generic from src");
    }
  }
}

void checkReturn(const std::string &dir, const std::string &name, Model target,
                 const clang::NamedDecl *decl,
                 const TranslationRule::ExprRule &rule) {
  auto function = decl->getAsFunction();
  auto type =
      function ? function->getType()
               : llvm::cast<clang::VarDecl>(decl)->getType()->getPointeeType();
  auto function_type = type->getAs<clang::FunctionType>();
  assert(function_type &&
         "expression rule is neither a function nor a function pointer");
  // A pointer to the place that a reference refers to is made from one to an
  // argument, which a Rust reference to something else doesn't give.
  if (model_ == Model::kRefCount &&
      function_type->getReturnType()->isReferenceType() &&
      rule.return_type.is_reference && !rule.refExprBase()) {
    llvm::errs() << "rules/" << dir << ' ' << name << ": the "
                 << (target == Model::kRefCount ? "refcount" : "unsafe")
                 << " target returns a reference to neither an argument nor "
                    "an element of one; return a Ptr instead\n";
    llvm::report_fatal_error("Expr rule returns an opaque reference");
  }
}

void addRule(clang::ASTContext &ctx, const std::string &dir,
             const std::string &name, const clang::NamedDecl *decl) {
  auto rule = findRule(Model::kUnsafe, dir, name);
  auto target = Model::kUnsafe;
  if (model_ == Model::kRefCount) {
    if (auto refcount_rule = findRule(model_, dir, name)) {
      rule = refcount_rule;
      target = model_;
    }
  }
  assert(rule && "rule has no target");
  if (!name.starts_with('f')) {
    auto keys = RuleKeys::GetTypeKeys(*sema_, decl);
    assert(!keys.empty() && "type rule has no key");
    for (auto key : keys) {
      types_.emplace(
          key, TypeRuleDecl{decl, TranslationRule::ParseTypeRuleJSON(*rule)});
    }
    return;
  }
  auto expr_rule = TranslationRule::ParseExprRuleJSON(*rule);
  if (auto function = decl->getAsFunction()) {
    checkGenerics(dir, name, function, expr_rule);
  } else {
    assert(llvm::isa<clang::VarDecl>(decl) &&
           "expression rule is neither a function nor a variable");
  }
  checkReturn(dir, name, target, decl, expr_rule);
  auto keys = RuleKeys::GetExprKeys(*sema_, decl);
  assert(!keys.empty() && "expression rule has no key");
  auto function = decl->getAsFunction();
  bool has_pack = function && function->getNumParams() > 0 &&
                  function->parameters().back()->isParameterPack();
  for (const auto &key : keys) {
    auto it = exprs_.emplace(
        key, ExprRuleDecl{decl, TranslationRule::ParseExprRuleJSON(*rule)});
    if (has_pack) {
      it->second.rule.params.pop_back();
    }
  }
}

void addCxxRules(clang::ASTContext &ctx, const clang::NamespaceDecl *rules) {
  for (auto child : rules->decls()) {
    auto ns = llvm::dyn_cast<clang::NamespaceDecl>(child);
    if (!ns) {
      continue;
    }
    auto dir = ns->getName();
    bool is_rule_dir = dir.consume_front("cpp2rust_rules_");
    if (!is_rule_dir) {
      llvm::report_fatal_error("rule namespace is not named after a rule dir");
    }
    for (auto decl : ns->decls()) {
      auto named = llvm::cast<clang::NamedDecl>(decl);
      if (!isRuleName(named->getName())) {
        llvm::report_fatal_error("declaration is not a rule");
      }
      addRule(ctx, dir.str(), named->getName().str(), named);
    }
  }
}

void addCRule(clang::ASTContext &ctx, const clang::NamedDecl *decl) {
  auto identifier = decl->getName();
  if (!identifier.consume_front("cpp2rust_rules_")) {
    return;
  }
  auto [dir, name] = identifier.rsplit('_');
  if (!isRuleName(name)) {
    llvm::report_fatal_error("declaration is not a rule");
  }
  addRule(ctx, dir.str(), name.str(), decl);
}

struct ExprMatch {
  ExprRuleDecl *rule_decl = nullptr;
  llvm::ArrayRef<clang::TemplateArgument> args;
};

ExprMatch findExpr(const clang::Expr *use) {
  ExprMatch best;
  auto consider = [&](const RuleKeys::ExprKey &key) {
    auto [begin, end] = exprs_.equal_range(key);
    for (auto it = begin; it != end; ++it) {
      auto args = AstMatcher::Match(*sema_, use, it->second.decl);
      if (!args) {
        continue;
      }
      if (best.rule_decl) {
        auto better = AstMatcher::MoreSpecialized(*sema_, use, it->second.decl,
                                                  best.rule_decl->decl);
        if (!better) {
          use->dump(llvm::errs(), sema_->Context);
          it->second.decl->dump(llvm::errs());
          best.rule_decl->decl->dump(llvm::errs());
          llvm::report_fatal_error(
              "use matches several rules, none more specialized");
        }
        if (better != it->second.decl) {
          continue;
        }
      }
      best = {&it->second, *args};
    }
  };
  auto key = RuleKeys::GetExprKey(sema_->Context, use);
  if (!key) {
    return best;
  }
  consider(*key);
  if (auto member = std::get_if<RuleKeys::Member>(&*key)) {
    consider(RuleKeys::Unqualified{member->name});
  }
  if (std::holds_alternative<RuleKeys::Constructor>(*key)) {
    auto type = RuleDecls::SkipImplicit(use)->getType();
    if (auto record = type.getCanonicalType()->getAsCXXRecordDecl();
        record && !type->isDependentType() && !IsUserDefinedDecl(record)) {
      consider(RuleKeys::kAnyConstructor);
    }
  }
  return best;
}

struct TypeRuleMatch {
  TypeRuleDecl *rule_decl = nullptr;
  AstMatcher::TypeMatch match;
};

TypeRuleMatch findType(clang::QualType use) {
  TypeRuleMatch best;
  auto &ctx = sema_->Context;
  auto consider = [&](clang::QualType type, bool templates) {
    for (auto key : RuleKeys::GetTypeKeys(ctx, type)) {
      auto [begin, end] = types_.equal_range(key);
      for (auto it = begin; it != end; ++it) {
        if (!templates && llvm::isa<clang::TemplateDecl>(it->second.decl)) {
          continue;
        }
        if (best.rule_decl && best.rule_decl->decl == it->second.decl) {
          continue;
        }
        auto match = AstMatcher::MatchType(*sema_, type, it->second.decl);
        if (!match) {
          continue;
        }
        if (best.rule_decl) {
          auto better = AstMatcher::MoreSpecializedType(*sema_, it->second.decl,
                                                        best.rule_decl->decl);
          if (!better) {
            type.dump(llvm::errs(), ctx);
            it->second.decl->dump(llvm::errs());
            best.rule_decl->decl->dump(llvm::errs());
            llvm::report_fatal_error(
                "type matches several rules, none more specialized");
          }
          if (better != it->second.decl) {
            continue;
          }
        }
        best = {&it->second, *std::move(match)};
      }
    }
  };
  auto skipped = RuleDecls::SkipInternalTypedefs(ctx, use);
  if (RuleDecls::SpelledTypedef(ctx, skipped) !=
      RuleDecls::SpelledTypedef(ctx, use)) {
    consider(use, /*templates=*/false);
    if (best.rule_decl) {
      return best;
    }
  }
  use = skipped;
  if (auto tag = use->getAsTagDecl();
      tag &&
      (IsUserDefinedDecl(tag) || tag->hasAttr<clang::TransparentUnionAttr>())) {
    return best;
  }
  consider(use, /*templates=*/true);
  if (!best.rule_decl) {
    auto spelled = RuleDecls::SpelledTypedef(ctx, use);
    if (spelled && !IsUserDefinedDecl(spelled)) {
      return findType(use.getCanonicalType());
    }
  }
  return best;
}

Matcher::Bindings getBindings(const clang::NamedDecl *rule,
                              llvm::ArrayRef<clang::TemplateArgument> args) {
  Matcher::Bindings bindings;
  auto tmpl = llvm::dyn_cast<clang::TemplateDecl>(rule);
  if (!tmpl) {
    return bindings;
  }
  auto params = tmpl->getTemplateParameters();
  for (unsigned i = 0; i < params->size() && i < args.size(); ++i) {
    auto name = params->getParam(i)->getName();
    unsigned n = 0;
    if (!name.consume_front("T") || name.getAsInteger(10, n)) {
      continue;
    }
    bindings.resize(std::max<size_t>(bindings.size(), n));
    bindings[n - 1] = args[i];
  }
  return bindings;
}

// The calls that return a reference whose object is only read.
std::unordered_set<const clang::Expr *> read_calls_;
// The local variables that no pointer is made to, see SetBorrowed.
std::unordered_set<const clang::VarDecl *> borrowed_vars_;

// The type that generic n is bound to, if any.
clang::QualType getBoundType(const Matcher::Bindings &bindings, unsigned n) {
  if (n && n <= bindings.size() &&
      bindings[n - 1].getKind() == clang::TemplateArgument::Type) {
    return bindings[n - 1].getAsType();
  }
  return {};
}

bool mentionsType(const TranslationRule::BoundArg &arg,
                  llvm::function_ref<bool(unsigned)> pred) {
  return pred(arg.generic) || llvm::any_of(arg.args, [&](const auto &nested) {
           return mentionsType(nested, pred);
         });
}

// Whether user code may be given the reference to the object that a parameter
// refers to: an operation that a bound requires of a type that is not
// primitive, e.g., the operator< of the elements of a std::array, or another
// user-defined type that a bound relates to the object, e.g., an allocator.
bool userCodeSeesObject(clang::ASTContext &ctx,
                        const TranslationRule::ExprRule &rule,
                        const Matcher::Bindings &bindings,
                        clang::QualType object) {
  auto is_object = [&](unsigned n) {
    auto type = getBoundType(bindings, n);
    return !type.isNull() && ctx.hasSameUnqualifiedType(type, object);
  };
  auto is_other_user_type = [&](unsigned n) {
    auto type = getBoundType(bindings, n);
    auto *tag = type.isNull() ? nullptr : type->getAsTagDecl();
    return tag && IsUserDefinedDecl(tag) && !is_object(n);
  };
  bool is_primitive = object->isBuiltinType() || object->isPointerType();
  return llvm::any_of(rule.bounds, [&](const TranslationRule::Bound &bound) {
    auto mentions = [&](llvm::function_ref<bool(unsigned)> pred) {
      return mentionsType(bound.self, pred) ||
             llvm::any_of(bound.types, [&](const auto &arg) {
               return mentionsType(arg, pred);
             });
    };
    return mentions(is_object) &&
           (mentions(is_other_user_type) ||
            (!is_primitive && GetRequirement(ctx, bound.trait_name)));
  });
}

// Whether args are different local variables, which can be borrowed mutably at
// the same time.
bool areDistinctLocals(llvm::ArrayRef<const clang::Expr *> args) {
  std::unordered_set<const clang::ValueDecl *> vars;
  return llvm::all_of(args, [&](const clang::Expr *arg) {
    auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(arg->IgnoreParens());
    auto *var = ref ? llvm::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
    return var && var->hasLocalStorage() &&
           !var->getType()->isReferenceType() &&
           !ref->refersToEnclosingVariableOrCapture() &&
           vars.insert(var).second;
  });
}

// The type that generic n, which only the target has, stands for: that of what
// is passed to the parameters of type Tn. This is the reference that C++
// passes, or the object, if C++ code can't tell the difference: copying it runs
// no user code, none is given the reference, and the call doesn't return it for
// anything but to read it.
clang::QualType getPassedType(clang::ASTContext &ctx, const clang::Expr *expr,
                              const TranslationRule::ExprRule &rule, unsigned n,
                              const Matcher::Bindings &bindings) {
  // The rule of an elided copy is that of the call that it copies.
  auto *use = const_cast<clang::Expr *>(RuleDecls::SkipImplicit(expr));
  auto *call = llvm::dyn_cast<clang::CallExpr>(use);
  auto *construct = llvm::dyn_cast<clang::CXXConstructExpr>(use);
  auto all_args =
      call ? BuildUnifiedArgs(use, call->getArgs(), call->getNumArgs())
           : BuildUnifiedArgs(use, construct->getArgs(),
                              construct->getNumArgs());
  clang::QualType type;
  std::vector<const clang::Expr *> args;
  for (unsigned i = 0; i < rule.params.size(); ++i) {
    if (rule.params[i].generic == n) {
      type = GetParamType(use, i).value();
      args.push_back(all_args.at(i));
    }
  }
  assert(!type.isNull() && "generic types no parameter");
  auto object = type.getNonReferenceType().getUnqualifiedType();
  bool by_reference = !object.isTriviallyCopyableType(ctx) ||
                      userCodeSeesObject(ctx, rule, bindings, object) ||
                      (rule.return_type.type == std::format("T{}", n) &&
                       !read_calls_.contains(expr)) ||
                      (IsMutableLvalueReference(type) &&
                       !(object->isScalarType() && areDistinctLocals(args)));
  return by_reference ? type : object;
}

} // namespace

void Load(clang::Sema &sema, Model model) {
  auto &ctx = sema.Context;
  sema_ = &sema;
  model_ = model;
  exprs_.clear();
  read_calls_.clear();
  borrowed_vars_.clear();
  types_.clear();
  for (auto decl : ctx.getTranslationUnitDecl()->decls()) {
    auto named = llvm::dyn_cast<clang::NamedDecl>(decl);
    if (!named || !named->getIdentifier()) {
      continue;
    }
    if (!ctx.getLangOpts().CPlusPlus) {
      addCRule(ctx, named);
    } else if (auto ns = llvm::dyn_cast<clang::NamespaceDecl>(named);
               ns && ns->getName() == "cpp2rust_rules") {
      addCxxRules(ctx, ns);
    }
  }
}

Matcher::Match<TranslationRule::ExprRule> Search(clang::ASTContext &ctx,
                                                 const clang::Expr *expr) {
  if (ExprHasUserDefinedDecl(expr)) {
    return {};
  }
  auto match = findExpr(expr);
  if (!match.rule_decl) {
    return {};
  }
  auto &rule = match.rule_decl->rule;
  auto bindings = getBindings(match.rule_decl->decl, match.args);
  // A reference to a function, rather than a call of it, passes nothing.
  bool is_call = llvm::isa<clang::CallExpr, clang::CXXConstructExpr>(expr);
  for (const auto &param : rule.params) {
    auto n = param.generic;
    if (is_call && n && (n > bindings.size() || bindings[n - 1].isNull())) {
      auto type = getPassedType(ctx, expr, rule, n, bindings);
      bindings.resize(std::max<size_t>(bindings.size(), n));
      bindings[n - 1] = clang::TemplateArgument(type);
    }
  }
  return {&rule, std::move(bindings)};
}

clang::QualType iteratorElementType(clang::ASTContext &ctx,
                                    clang::QualType iterator) {
  iterator = iterator.getNonReferenceType().getUnqualifiedType();
  if (iterator->isPointerType()) {
    return iterator->getPointeeType().getUnqualifiedType();
  }
  if (auto *array = ctx.getAsArrayType(iterator)) {
    return array->getElementType().getUnqualifiedType();
  }
  auto *traits =
      RuleDecls::IteratorTraits(*sema_, iterator, clang::SourceLocation());
  assert(traits && "iterator has no std::iterator_traits");
  return RuleDecls::IteratorTraitsMember(*sema_, traits, "value_type")
      .getCanonicalType();
}

clang::QualType GetGenericType(clang::ASTContext &ctx, const clang::Expr *expr,
                               unsigned n) {
  auto [rule, bindings] = Search(ctx, expr);
  assert(rule && "expression must have a translation rule");
  if (n <= bindings.size() &&
      bindings[n - 1].getKind() == clang::TemplateArgument::Type) {
    return bindings[n - 1].getAsType();
  }
  auto iterator = iteratorOverGeneric(*rule, n);
  assert(iterator &&
         "generic is neither bound by the src nor the element of an iterator");
  return iteratorElementType(ctx, GetGenericType(ctx, expr, iterator));
}

clang::QualType GetGenericType(clang::ASTContext &ctx, clang::QualType type,
                               unsigned n) {
  return Search(ctx, type).second.at(n - 1).getAsType();
}

static clang::NamespaceDecl *GetNamespaceIn(clang::ASTContext &ctx,
                                            llvm::StringRef outer,
                                            llvm::StringRef trait) {
  for (auto *requirements :
       ctx.getTranslationUnitDecl()->lookup(&ctx.Idents.get(outer))) {
    auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(requirements);
    if (!ns) {
      continue;
    }
    for (auto *found : ns->lookup(&ctx.Idents.get(trait))) {
      if (auto *requirement = llvm::dyn_cast<clang::NamespaceDecl>(found)) {
        return requirement;
      }
    }
  }
  return nullptr;
}

clang::NamespaceDecl *GetRequirement(clang::ASTContext &ctx,
                                     llvm::StringRef trait) {
  return GetNamespaceIn(ctx, "cpp2rust_requirements", trait);
}

clang::NamespaceDecl *GetConcept(clang::ASTContext &ctx,
                                 llvm::StringRef trait) {
  return GetNamespaceIn(ctx, "cpp2rust_concepts", trait);
}

static clang::NamespaceDecl *GetEnclosingIn(const clang::Decl *decl,
                                            llvm::StringRef outer) {
  for (auto *context = decl->getDeclContext(); context;
       context = context->getParent()) {
    auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(
        const_cast<clang::DeclContext *>(context));
    if (!ns) {
      continue;
    }
    auto *parent = llvm::dyn_cast<clang::NamespaceDecl>(ns->getParent());
    if (parent && parent->getName() == outer &&
        parent->getParent()->isTranslationUnit()) {
      return ns;
    }
  }
  return nullptr;
}

clang::NamespaceDecl *GetEnclosingRequirement(const clang::Decl *decl) {
  return GetEnclosingIn(decl, "cpp2rust_requirements");
}

clang::NamespaceDecl *GetEnclosingConcept(const clang::Decl *decl) {
  return GetEnclosingIn(decl, "cpp2rust_concepts");
}

clang::NamespaceDecl *GetOptionalClauses(clang::NamespaceDecl *requirement) {
  for (auto *found : requirement->lookup(
           &requirement->getASTContext().Idents.get("optional_clauses"))) {
    if (auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(found)) {
      return ns;
    }
  }
  return nullptr;
}

std::vector<clang::QualType>
GetRequirementTypes(const clang::FunctionDecl *method) {
  std::vector<clang::QualType> types;
  for (const auto &arg : method->getTemplateSpecializationArgs()->asArray()) {
    if (arg.getKind() == clang::TemplateArgument::Pack) {
      for (const auto &element : arg.pack_elements()) {
        types.push_back(element.getAsType());
      }
    } else {
      types.push_back(arg.getAsType());
    }
  }
  return types;
}

std::unordered_set<std::string>
GetBoundTraits(Model model, const std::string &dir, const std::string &name) {
  std::unordered_set<std::string> traits;
  auto rule = findRule(model, dir, name);
  if (!rule) {
    rule = findRule(Model::kUnsafe, dir, name);
  }
  auto bounds = rule ? rule->getArray("bounds") : nullptr;
  if (!bounds) {
    return traits;
  }
  std::function<void(const llvm::json::Value &)> add_projections =
      [&](const llvm::json::Value &value) {
        if (auto *arr = value.getAsArray()) {
          llvm::for_each(*arr, add_projections);
        } else if (auto *obj = value.getAsObject()) {
          if (auto *projection = obj->getObject("projection")) {
            traits.insert(projection->getString("trait")->str());
          }
          for (const auto &[key, elem] : *obj) {
            add_projections(elem);
          }
        }
      };
  for (const auto &bound : *bounds) {
    traits.insert(bound.getAsObject()->getString("trait")->str());
    add_projections(bound);
  }
  return traits;
}

bool HasExprRule(const clang::FunctionDecl *decl) {
  auto key = RuleKeys::GetDeclKey(decl);
  if (!key) {
    return false;
  }
  auto member = std::get_if<RuleKeys::Member>(&*key);
  return exprs_.contains(*key) ||
         (member && exprs_.contains(RuleKeys::Unqualified{member->name}));
}

Matcher::Match<TranslationRule::TypeRule> Search(clang::ASTContext &ctx,
                                                 clang::QualType qual_type) {
  auto match = findType(qual_type);
  if (!match.rule_decl) {
    return {};
  }
  auto bindings = getBindings(match.rule_decl->decl, match.match.args);
  if (auto generic = match.rule_decl->rule.generic) {
    return Search(ctx, bindings.at(generic - 1).getAsType());
  }
  return {&match.rule_decl->rule, std::move(bindings)};
}

std::vector<unsigned> GetDefaultedGenerics(clang::ASTContext &ctx,
                                           clang::QualType qual_type) {
  auto match = findType(qual_type);
  if (!match.rule_decl) {
    return {};
  }
  if (auto generic = match.rule_decl->rule.generic) {
    auto bindings = getBindings(match.rule_decl->decl, match.match.args);
    return GetDefaultedGenerics(ctx, bindings.at(generic - 1).getAsType());
  }
  auto *alias =
      llvm::dyn_cast<clang::TypeAliasTemplateDecl>(match.rule_decl->decl);
  if (!alias) {
    return {};
  }
  auto *pattern = alias->getTemplatedDecl()
                      ->getUnderlyingType()
                      ->getAs<clang::TemplateSpecializationType>();
  if (!pattern) {
    return {};
  }
  auto *tmpl = llvm::dyn_cast_or_null<clang::ClassTemplateDecl>(
      pattern->getTemplateName().getAsTemplateDecl());
  auto *spec = llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
      qual_type.getCanonicalType()->getAsCXXRecordDecl());
  if (!tmpl || !spec ||
      spec->getSpecializedTemplate()->getCanonicalDecl() !=
          tmpl->getCanonicalDecl()) {
    return {};
  }
  auto args = spec->getTemplateArgs().asArray();
  auto *params = tmpl->getTemplateParameters();
  std::vector<unsigned> defaulted;
  for (auto [i, arg] : llvm::enumerate(pattern->template_arguments())) {
    if (i >= args.size() || arg.getKind() != clang::TemplateArgument::Type) {
      continue;
    }
    auto *param = arg.getAsType()->getAs<clang::TemplateTypeParmType>();
    if (!param || !param->getDecl()) {
      continue;
    }
    auto name = param->getDecl()->getName();
    unsigned n = 0;
    if (!name.consume_front("T") || name.getAsInteger(10, n)) {
      continue;
    }
    if (clang::isSubstitutedDefaultArgument(ctx, args[i], params->getParam(i),
                                            args, params->getDepth())) {
      defaulted.push_back(n);
    }
  }
  return defaulted;
}

const TranslationRule::ExprRule *GetExprRule(clang::ASTContext &ctx,
                                             const clang::Expr *expr) {
  return Search(ctx, expr).first;
}

bool MapsToPointer(clang::ASTContext &ctx, clang::QualType qual_type) {
  auto rule = Search(ctx, qual_type).first;
  if (!rule) {
    return pointsToUserType(qual_type);
  }
  return rule->type_info.is_pointer();
}

bool MapsToRefcountPointer(clang::ASTContext &ctx, clang::QualType qual_type) {
  auto rule = Search(ctx, qual_type).first;
  if (!rule) {
    return model_ == Model::kRefCount && pointsToUserType(qual_type);
  }
  return rule->type_info.is_refcount_pointer;
}

bool ReturnsPointer(clang::ASTContext &ctx, const clang::Expr *expr) {
  auto rule = Search(ctx, expr).first;
  return rule && rule->return_type.is_pointer();
}

// Whether generic n, which only the target has, is bound to an object.
static bool isPassedObject(clang::ASTContext &ctx, const clang::Expr *expr,
                           unsigned n) {
  auto *tmpl =
      llvm::dyn_cast<clang::TemplateDecl>(findExpr(expr).rule_decl->decl);
  if (tmpl && n <= tmpl->getTemplateParameters()->size()) {
    return false;
  }
  auto type = getBoundType(Search(ctx, expr).second, n);
  return !type.isNull() && !type->isReferenceType();
}

bool PassesObject(clang::ASTContext &ctx, const clang::Expr *expr,
                  unsigned index) {
  auto *rule = GetExprRule(ctx, expr);
  return index < rule->params.size() &&
         isPassedObject(ctx, expr, rule->params[index].generic);
}

bool ReturnsObject(clang::ASTContext &ctx, const clang::Expr *expr) {
  auto *rule = GetExprRule(ctx, expr);
  return rule && llvm::any_of(rule->params, [&](const auto &param) {
           return rule->return_type.type == std::format("T{}", param.generic) &&
                  isPassedObject(ctx, expr, param.generic);
         });
}

void SetOnlyRead(const clang::Expr *call) { read_calls_.insert(call); }

bool ConstructsWithAccess(clang::ASTContext &ctx, const clang::Expr *init) {
  init = init->IgnoreImplicit();
  if (auto *cast = clang::dyn_cast<clang::CXXFunctionalCastExpr>(init);
      cast && cast->getCastKind() == clang::CK_ConstructorConversion) {
    return ConstructsWithAccess(ctx, cast->getSubExpr());
  }
  auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(init);
  if (!construct) {
    return false;
  }
  if (construct->isElidable()) {
    return ConstructsWithAccess(ctx, construct->getArg(0));
  }
  auto *rule = GetExprRule(ctx, construct);
  return rule && rule->ret.is_object_access;
}

void SetBorrowed(const clang::VarDecl *var) { borrowed_vars_.insert(var); }

bool IsBorrowed(const clang::VarDecl *var) {
  return borrowed_vars_.contains(var);
}

bool BorrowsArg(clang::ASTContext &ctx, const clang::Expr *expr,
                unsigned index) {
  auto *rule = GetExprRule(ctx, expr);
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  if (!call || index >= rule->params.size() ||
      !rule->params[index].is_object_access) {
    return false;
  }
  auto *use = const_cast<clang::CallExpr *>(call);
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(
      BuildUnifiedArgs(use, use->getArgs(), use->getNumArgs())
          .at(index)
          ->IgnoreParens());
  auto *var = ref ? clang::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
  return var && IsBorrowed(var);
}

std::vector<clang::Expr *> GetRuleArgs(clang::ASTContext &ctx,
                                       clang::Expr *expr, clang::Expr **args,
                                       unsigned num_args) {
  auto all_args = BuildUnifiedArgs(expr, args, num_args);
  for (unsigned i = 0; i < all_args.size(); ++i) {
    auto *copy =
        clang::dyn_cast<clang::CXXConstructExpr>(all_args[i]->IgnoreImplicit());
    if (copy && copy->getConstructor()->isCopyOrMoveConstructor() &&
        GetParamReferenceMarker(ctx, expr, i)) {
      all_args[i] = copy->getArg(0);
    }
    // No reference is bound to an object that is passed itself.
    if (auto *temporary =
            clang::dyn_cast<clang::MaterializeTemporaryExpr>(all_args[i]);
        temporary && PassesObject(ctx, expr, i)) {
      all_args[i] = temporary->getSubExpr();
    }
  }
  return all_args;
}

clang::Expr *GetReferencedArg(clang::ASTContext &ctx, const clang::Expr *expr,
                              bool *element) {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr->IgnoreParens());
  if (!call || !call->isGLValue()) {
    return nullptr;
  }
  auto *rule = GetExprRule(ctx, call);
  auto *base = rule ? rule->refExprBase() : nullptr;
  if (!base) {
    return nullptr;
  }
  if (element) {
    *element = rule->refExprOperand()->size() > 1;
  }
  auto *callee = const_cast<clang::CallExpr *>(call);
  return GetRuleArgs(ctx, callee, callee->getArgs(),
                     callee->getNumArgs())[base->n];
}

clang::Expr *GetReturnedArg(clang::ASTContext &ctx, const clang::Expr *expr) {
  bool element;
  auto *arg = GetReferencedArg(ctx, expr, &element);
  if (!arg || element || GetExprRule(ctx, expr)->refExprEffect().empty()) {
    return nullptr;
  }
  // The argument of a chain of such calls is that of the innermost one.
  auto *inner = GetReturnedArg(ctx, arg);
  return inner ? inner : arg;
}

bool ReturnsInSlot(clang::ASTContext &ctx, const clang::Expr *expr) {
  auto rule = Search(ctx, expr).first;
  return rule && rule->usesRet();
}

const std::vector<std::string> *
GetMappedTypeTraits(const clang::CXXRecordDecl *record) {
  auto &ctx = record->getASTContext();
  auto rule = Search(ctx, ctx.getCanonicalTagType(record)).first;
  return rule ? &rule->type_info.derives : nullptr;
}

bool ReturnsReference(const clang::Expr *expr) {
  if (ExprHasUserDefinedDecl(expr)) {
    return false;
  }
  auto match = findExpr(expr);
  return match.rule_decl && match.rule_decl->decl->getAsFunction()
                                ->getReturnType()
                                ->isReferenceType();
}

clang::QualType GetReferenceReturnedByReference(const clang::Expr *expr) {
  if (ExprHasUserDefinedDecl(expr)) {
    return {};
  }
  auto match = findExpr(expr);
  if (!match.rule_decl) {
    return {};
  }
  auto *function = match.rule_decl->decl->getAsFunction();
  if (!function || !function->getReturnType()->isReferenceType()) {
    return {};
  }
  auto pointee = function->getReturnType()->getPointeeType();
  auto *tmpl = function->getDescribedFunctionTemplate();
  if (!tmpl || !pointee->isDependentType()) {
    return {};
  }
  clang::MultiLevelTemplateArgumentList args(tmpl, match.args, /*Final=*/false);
  clang::Sema::InstantiatingTemplate inst(
      *sema_, expr->getBeginLoc(), const_cast<clang::FunctionDecl *>(function));
  auto type = sema_->SubstType(pointee, args, expr->getBeginLoc(),
                               clang::DeclarationName());
  return !type.isNull() && type->isReferenceType() ? type : clang::QualType();
}

static bool BindsGenericToReference(const TranslationRule::TypeInfo &param,
                                    const Matcher::Bindings &bindings) {
  auto type = getBoundType(bindings, param.generic);
  return !type.isNull() && type->isReferenceType();
}

bool ParamBindsReference(clang::ASTContext &ctx, const clang::Expr *expr,
                         unsigned index) {
  return GetParamReferenceMarker(ctx, expr, index).has_value() ||
         ParamIsParameterObject(ctx, expr, index);
}

bool ParamIsParameterObject(clang::ASTContext &ctx, const clang::Expr *expr,
                            unsigned index) {
  auto rule = Search(ctx, expr).first;
  assert(rule && "expression must have a translation rule");
  return index < rule->params.size() && rule->params[index].is_parameter_object;
}

std::optional<TranslationRule::ReferenceMarker>
GetParamReferenceMarker(clang::ASTContext &ctx, const clang::Expr *expr,
                        unsigned index) {
  using TranslationRule::ReferenceMarker;
  auto [rule, bindings] = Search(ctx, expr);
  assert(rule && "expression must have a translation rule");
  if (index >= rule->params.size()) {
    return std::nullopt;
  }
  auto &param = rule->params[index];
  if (param.reference_marker) {
    return param.reference_marker;
  }
  if (param.is_object_access && !BorrowsArg(ctx, expr, index)) {
    return ReferenceMarker::kLvalue;
  }
  if (!BindsGenericToReference(param, bindings)) {
    return std::nullopt;
  }
  auto type = bindings[param.generic - 1].getAsType();
  if (!IsReferenceToObject(type)) {
    return std::nullopt;
  }
  bool is_const = type->getPointeeType().isConstQualified();
  if (type->isLValueReferenceType()) {
    return is_const ? ReferenceMarker::kLvalueConst : ReferenceMarker::kLvalue;
  }
  return is_const ? ReferenceMarker::kRvalueConst : ReferenceMarker::kRvalue;
}

bool ParamIsPointer(clang::ASTContext &ctx, const clang::Expr *expr,
                    unsigned index) {
  auto [rule, bindings] = Search(ctx, expr);
  assert(rule && "expression must have a translation rule");
  auto &param = rule->params.at(index);
  return param.is_pointer() || param.reference_marker.has_value() ||
         param.is_parameter_object ||
         BindsGenericToReference(param, bindings) ||
         (param.is_object_access && !BorrowsArg(ctx, expr, index));
}

bool ParamTakesPointerValue(const clang::Expr *expr, unsigned index) {
  if (HasReceiver(const_cast<clang::Expr *>(expr)) && index == 0) {
    return true;
  }
  auto match = findExpr(expr);
  assert(match.rule_decl && "expression must have a translation rule");
  if (auto &params = match.rule_decl->rule.params;
      index < params.size() && params[index].is_parameter_object) {
    return false;
  }
  auto decl = match.rule_decl->decl;
  auto function = decl->getAsFunction();
  auto type =
      function ? function->getType()
               : llvm::cast<clang::VarDecl>(decl)->getType()->getPointeeType();
  auto proto = type->getAs<clang::FunctionProtoType>();
  assert(proto && "expression rule is neither a function nor a function "
                  "pointer");
  return index >= proto->getNumParams() ||
         !proto->getParamType(index)->isReferenceType();
}

clang::Expr *BuildParamConversion(clang::ASTContext &ctx,
                                  const clang::Expr *expr, unsigned index,
                                  clang::Expr *arg) {
  auto [rule, bindings] = Search(ctx, expr);
  assert(rule && "expression must have a translation rule");
  auto n = rule->params.at(index).generic;
  if (!n) {
    return nullptr;
  }
  auto &binding = bindings.at(n - 1);
  assert(binding.getKind() == clang::TemplateArgument::Type &&
         "parameter typed by a non-type generic");
  auto target = binding.getAsType();
  if ((arg->getType()->isArrayType() && target->isPointerType()) ||
      ctx.hasSameUnqualifiedType(arg->getType().getNonReferenceType(),
                                 target.getNonReferenceType())) {
    return nullptr;
  }
  auto *init = BuildInitExpr(*sema_, target, arg, arg->getExprLoc());
  assert(init && "argument cannot be converted to the parameter type");
  return init;
}

const clang::CXXNewExpr *GetInPlaceConstruction(const RequirementImpl &impl) {
  auto *body =
      clang::cast<clang::CompoundStmt>(impl.methods.front()->getBody());
  auto *ret = clang::dyn_cast<clang::ReturnStmt>(body->body_front());
  return ret ? clang::dyn_cast<clang::CXXNewExpr>(
                   ret->getRetValue()->IgnoreParenCasts())
             : nullptr;
}

// Whether C++ code can't tell if the object that impl constructs is constructed
// earlier and moved: its constructor only sets fields to values.
static bool ConstructsValue(clang::ASTContext &ctx,
                            const RequirementImpl &impl) {
  auto *create = GetInPlaceConstruction(impl);
  auto *record = impl.types.front()->getAsCXXRecordDecl();
  if (!create || (record && !record->canPassInRegisters())) {
    return false;
  }
  // The conversions of the arguments are a part of the construction.
  if (create->getInitializer() &&
      llvm::any_of(create->getInitializer()->children(), [&](auto *arg) {
        return clang::cast<clang::Expr>(arg)->HasSideEffects(ctx);
      })) {
    return false;
  }
  auto *construct = create->getConstructExpr();
  if (!construct || construct->getConstructor()->isTrivial()) {
    return true;
  }
  const clang::FunctionDecl *ctor;
  auto *body = clang::dyn_cast_or_null<clang::CompoundStmt>(
      construct->getConstructor()->getBody(ctor));
  return body && body->body_empty() &&
         llvm::all_of(clang::cast<clang::CXXConstructorDecl>(ctor)->inits(),
                      [&](const clang::CXXCtorInitializer *field) {
                        auto *ref = clang::dyn_cast<clang::DeclRefExpr>(
                            field->getInit()->IgnoreParenImpCasts());
                        return field->getInit()->isEvaluatable(ctx) ||
                               (ref &&
                                clang::isa<clang::ParmVarDecl>(ref->getDecl()));
                      });
}

const RequirementImpl *
GetForwardedTo(llvm::ArrayRef<RequirementImpl> requirements,
               const clang::Expr *call) {
  auto impl = llvm::find_if(requirements, [&](const auto &impl) {
    return llvm::is_contained(impl.calls, call);
  });
  return impl != requirements.end() ? &*impl : nullptr;
}

clang::Expr *BuildForwardedObject(clang::ASTContext &ctx,
                                  const RequirementImpl &impl,
                                  const clang::Expr *call,
                                  llvm::ArrayRef<clang::Expr *> args) {
  // The constructor reads its arguments after all of them are evaluated.
  if (!ConstructsValue(ctx, impl) ||
      (args.size() > 1 && llvm::any_of(args, [&](auto *arg) {
         return arg->HasSideEffects(ctx);
       }))) {
    return nullptr;
  }
  return BuildInitExpr(*sema_, impl.types.front().getCanonicalType(), args,
                       call->getExprLoc());
}

bool IsLibcPassthrough(clang::ASTContext &ctx, const clang::Expr *expr) {
  const auto *tgt_ir = GetExprRule(ctx, expr);
  if (tgt_ir == nullptr || !tgt_ir->body.empty() || !tgt_ir->is_extern) {
    return false;
  }
  if (const auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    expr = call->getCallee();
  }
  const auto *ref =
      clang::dyn_cast<clang::DeclRefExpr>(expr->IgnoreParenImpCasts());
  const auto *decl = ref != nullptr ? ref->getDecl() : nullptr;
  return decl != nullptr &&
         decl->getASTContext().getSourceManager().isInSystemHeader(
             decl->getLocation());
}

} // namespace cpp2rust::RuleRegistry
