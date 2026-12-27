// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/rules/rules_loader.h"

#include <clang/AST/ASTContext.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/LangOptions.h>
#include <clang/Lex/Lexer.h>
#include <clang/Lex/Preprocessor.h>
#include <clang/Sema/Lookup.h>
#include <clang/Sema/Sema.h>
#include <clang/Sema/TemplateDeduction.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/Support/Error.h>
#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/JSON.h>
#include <llvm/Support/MemoryBuffer.h>

#include <cassert>
#include <filesystem>
#include <format>
#include <ranges>
#include <set>
#include <string>
#include <unordered_set>
#include <variant>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"
#include "logging.h"

namespace cpp2rust::RulesLoader {

namespace {

using RuleUse = std::variant<const clang::Expr *, clang::QualType>;

bool IsDefaultInit(const clang::Expr *expr) {
  if (auto *list = llvm::dyn_cast<clang::InitListExpr>(expr)) {
    auto *syntactic = list->isSyntacticForm() ? list : list->getSyntacticForm();
    return syntactic->getNumInits() == 0;
  }
  if (auto *construct = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    return construct->getConstructor()->isDefaultConstructor();
  }
  return llvm::isa<clang::ImplicitValueInitExpr, clang::CXXScalarValueInitExpr>(
      expr);
}

class RuleUsageCollector
    : public clang::RecursiveASTVisitor<RuleUsageCollector> {
public:
  RuleUsageCollector(clang::Sema &sema, std::unordered_set<std::string> &keys,
                     std::vector<RuleUse> &uses)
      : ctx_(sema.Context), sema_(sema), keys_(keys), uses_(uses) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (decl && !llvm::isa<clang::TranslationUnitDecl>(decl) &&
        !decl->getParentFunctionOrMethod() &&
        ctx_.getSourceManager().isInSystemHeader(DefinitionLocation(decl))) {
      return true;
    }
    if (auto *function = llvm::dyn_cast_or_null<clang::FunctionDecl>(decl);
        function && function->isDeleted()) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  static clang::SourceLocation DefinitionLocation(const clang::Decl *decl) {
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
        spec && spec->isExplicitInstantiationOrSpecialization() &&
        !spec->isExplicitSpecialization()) {
      return spec->getSpecializedTemplate()->getLocation();
    }
    return decl->getLocation();
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (auto *spec =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
        spec && IsLibraryOnlySpecialization(spec)) {
      return true;
    }
    if (decl->isThisDeclarationADefinition() && !decl->isDependentType() &&
        IsConvertibleCXXRecordDecl(decl) &&
        (decl->isStruct() || decl->isClass()) && !decl->isAbstract()) {
      DefineImplicitMembers(sema_, decl);
    }
    return true;
  }

  bool VisitExpr(clang::Expr *expr) {
    if (expr->getType().isNull() || expr->isTypeDependent() ||
        expr->isValueDependent()) {
      return true;
    }
    AddKey(ExprKey(ctx_, expr));
    AddType(expr->getType());
    uses_.push_back(expr);
    return true;
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    AddType(decl->getType());
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    AddReferencedDecl(expr->getDecl());
    return true;
  }

  bool VisitMemberExpr(clang::MemberExpr *expr) {
    AddReferencedDecl(expr->getMemberDecl());
    auto object = expr->getBase()->getType();
    if (expr->isArrow()) {
      object = object->getPointeeType();
    }
    AddMemberKey(object, MemberName(expr->getMemberDecl()->getDeclName()));
    return true;
  }

  bool VisitCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr) {
    if (auto method = llvm::dyn_cast_or_null<clang::CXXMethodDecl>(
            expr->getDirectCallee());
        method && expr->getNumArgs() > 0) {
      AddMemberKey(expr->getArg(0)->getType(),
                   MemberName(method->getDeclName()));
    }
    return true;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    AddReferencedDecl(expr->getConstructor());
    return true;
  }

  bool VisitEnumDecl(clang::EnumDecl *decl) {
    AddType(decl->getIntegerType());
    AddType(decl->getPromotionType());
    return true;
  }

  bool VisitTypedefNameDecl(clang::TypedefNameDecl *decl) {
    AddType(decl->getUnderlyingType());
    return true;
  }

  bool VisitTypeLoc(clang::TypeLoc loc) {
    AddType(loc.getType());
    return true;
  }

private:
  void AddKey(const std::string &key) {
    if (!key.empty()) {
      keys_.insert(key);
    }
  }

  void AddMemberKey(clang::QualType object, const std::string &name) {
    if (object.isNull() || object->isDependentType()) {
      return;
    }
    auto record = object.getNonReferenceType()->getAsCXXRecordDecl();
    if (!record ||
        !ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
      return;
    }
    AddKey(MemberKey(ClassKey(record), name));
  }

  void AddReferencedDecl(const clang::ValueDecl *decl) {
    AddType(decl->getType());
    if (const auto *fn = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
      for (const auto *redecl : fn->redecls()) {
        AddType(redecl->getReturnType());
        for (const auto *param : redecl->parameters()) {
          AddType(param->getType());
        }
      }
    }
  }

  void AddType(clang::QualType type) {
    if (type.isNull() || type->isDependentType() ||
        !seen_.insert(type.getAsOpaquePtr()).second) {
      return;
    }
    AddKey(TypeKey(type));
    if (const auto *alias =
            llvm::dyn_cast<clang::TypedefType>(type.getTypePtr())) {
      AddKey(DeclKey(alias->getDecl()));
      if (const auto *record = llvm::dyn_cast<clang::RecordDecl>(
              alias->getDecl()->getDeclContext())) {
        AddKey(ClassKey(record));
      }
    }
    if (auto desugared = type.getSingleStepDesugaredType(ctx_);
        desugared != type) {
      if (const auto *spec = llvm::dyn_cast<clang::TemplateSpecializationType>(
              type.getTypePtr())) {
        AddTemplateArgs(spec->template_arguments());
      }
      return AddType(desugared);
    }
    if (type->isBuiltinType() || type->isUndeducedType()) {
      return;
    }
    if (type->isPointerType() || type->isReferenceType()) {
      return AddType(type->getPointeeType());
    }
    if (const auto *member = type->getAs<clang::MemberPointerType>()) {
      AddType(ctx_.getCanonicalTagType(member->getMostRecentCXXRecordDecl()));
      return AddType(member->getPointeeType());
    }
    if (const auto *array = ctx_.getAsArrayType(type)) {
      return AddType(array->getElementType());
    }
    if (const auto *vector = type->getAs<clang::VectorType>()) {
      return AddType(vector->getElementType());
    }
    if (const auto *fn = type->getAs<clang::FunctionType>()) {
      AddType(fn->getReturnType());
      if (const auto *proto = llvm::dyn_cast<clang::FunctionProtoType>(fn)) {
        for (auto param : proto->param_types()) {
          AddType(param);
        }
      }
      return;
    }
    if (const auto *enum_decl = type->getAsEnumDecl()) {
      return AddType(enum_decl->getIntegerType());
    }
    if (type->isRecordType()) {
      if (auto *record = type->getAsCXXRecordDecl()) {
        if (const auto *spec =
                llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(
                    record)) {
          AddTemplateArgs(spec->getTemplateArgs().asArray());
        }
        if (ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
          AddSpecialMembers(record);
        }
        if (record->hasDefinition()) {
          uses_.push_back(type);
        }
        AddIterator(type, record);
      }
      return;
    }
    type.dump();
    assert(0 && "type is not scanned");
  }

  void AddSpecialMembers(clang::CXXRecordDecl *record) {
    if (!record->hasDefinition()) {
      return;
    }
    sema_.ForceDeclarationOfImplicitMembers(record->getDefinition());
    for (const auto *method : record->getDefinition()->methods()) {
      if (llvm::isa<clang::CXXConstructorDecl>(method) ||
          llvm::isa<clang::CXXDestructorDecl>(method) ||
          method->isCopyAssignmentOperator() ||
          method->isMoveAssignmentOperator()) {
        AddKey(FunctionKey(method));
      }
    }
  }

  void AddIterator(clang::QualType type, const clang::CXXRecordDecl *record) {
    // Builtin records (e.g., __va_list_tag) are not iterators and have no
    // location to instantiate std::iterator_traits at.
    if (record->isImplicit()) {
      return;
    }
    auto *traits =
        RuleDecls::IteratorTraits(sema_, type, record->getLocation());
    if (!traits) {
      return;
    }
    AddKey(kAnyIteratorKey);
    for (auto name : RuleDecls::kIteratorTraitsMembers) {
      AddType(RuleDecls::IteratorTraitsMember(sema_, traits, name));
    }
  }

  void AddTemplateArgs(llvm::ArrayRef<clang::TemplateArgument> args) {
    for (const auto &arg : args) {
      switch (arg.getKind()) {
      case clang::TemplateArgument::Type:
        AddType(arg.getAsType());
        break;
      case clang::TemplateArgument::Pack:
        AddTemplateArgs(arg.pack_elements());
        break;
      case clang::TemplateArgument::Null:
      case clang::TemplateArgument::Integral:
      case clang::TemplateArgument::NullPtr:
      case clang::TemplateArgument::Declaration:
      case clang::TemplateArgument::StructuralValue:
      case clang::TemplateArgument::Expression:
      case clang::TemplateArgument::Template:
        break;
      default:
        assert(0 && "template argument kind is not scanned");
        break;
      }
    }
  }

  clang::ASTContext &ctx_;
  clang::Sema &sema_;
  std::unordered_set<std::string> &keys_;
  std::vector<RuleUse> &uses_;
  llvm::DenseSet<const void *> seen_;
};

const llvm::json::Object &CIndex() {
  static const llvm::json::Object index =
      ReadIndex(std::filesystem::path(RULES_INDEX_DIR) / "c.json");
  return index;
}

const llvm::json::Object &CxxIndex() {
  static const llvm::json::Object index =
      ReadIndex(std::filesystem::path(RULES_INDEX_DIR) / "cpp.json");
  return index;
}

std::string WrapRule(const llvm::json::Object &rule, bool is_cxx) {
  auto dir = rule.getString("dir")->str();
  auto text = rule.getString("text")->str();
  if (!is_cxx) {
    return std::format("#define {0} cpp2rust_rules_{1}_{0}\n{2}#undef {0}\n",
                       rule.getString("name")->str(), dir, text);
  }
  return std::format(
      "namespace cpp2rust_rules {{\nnamespace cpp2rust_rules_{} {{\n{}}}\n}}\n",
      dir, text);
}

unsigned CxxStandard(const clang::LangOptions &opts) {
  if (opts.CPlusPlus26) {
    return 26;
  }
  if (opts.CPlusPlus23) {
    return 23;
  }
  if (opts.CPlusPlus20) {
    return 20;
  }
  if (opts.CPlusPlus17) {
    return 17;
  }
  if (opts.CPlusPlus14) {
    return 14;
  }
  return 11;
}

bool IsInStandard(const llvm::json::Object &entry, unsigned standard) {
  if (auto since = entry.getInteger("since"); since && *since > standard) {
    return false;
  }
  if (auto until = entry.getInteger("until"); until && *until <= standard) {
    return false;
  }
  return true;
}

class RequirementsLoader {
public:
  RequirementsLoader(const llvm::json::Object &requirements, unsigned standard,
                     std::unordered_set<std::string> &loaded)
      : requirements_(requirements), standard_(standard), loaded_(loaded) {}

  void Load(const std::string &trait) {
    if (!loaded_.insert(trait).second) {
      return;
    }
    auto entries = requirements_.getArray(trait);
    if (!entries) {
      return;
    }
    for (const auto &value : *entries) {
      const auto &entry = *value.getAsObject();
      if (!IsInStandard(entry, standard_)) {
        continue;
      }
      for (const auto &use : *entry.getArray("uses")) {
        Load(use.getAsString()->str());
      }
      text_ += "namespace " + entry.getString("namespace")->str() + " {\n" +
               entry.getString("text")->str() + "}\n";
      names_.push_back(trait);
    }
  }

  const std::string &Text() const { return text_; }

  const std::vector<std::string> &Names() const { return names_; }

private:
  const llvm::json::Object &requirements_;
  unsigned standard_;
  std::unordered_set<std::string> &loaded_;
  std::string text_;
  std::vector<std::string> names_;
};

std::string
BuildRulesEpilogue(const std::unordered_set<std::string> &keys,
                   const clang::LangOptions &opts, Model model,
                   std::unordered_set<std::string> &loaded_rules,
                   std::unordered_set<std::string> &loaded_requirements) {
  bool is_cxx = opts.CPlusPlus;
  const auto &index = is_cxx ? CxxIndex() : CIndex();
  unsigned standard = is_cxx ? CxxStandard(opts) : 0;
  auto common = index.getString("common");
  std::string includes;
  std::string out;
  if (loaded_rules.insert("common").second) {
    if (is_cxx) {
      includes += "#include <type_traits>\n#include <utility>\n";
      if (standard >= 20) {
        includes += "#include <compare>\n";
      }
    }
    if (!common->empty()) {
      out += "namespace cpp2rust_rules {\n" + common->str() + "}\n";
    }
  }
  auto rules = index.getObject("rules");
  RequirementsLoader requirements(*index.getObject("requirements"), standard,
                                  loaded_requirements);
  std::vector<std::string> candidates(keys.begin(), keys.end());
  candidates.push_back(kAnyClassKey);
  for (const auto &key : candidates) {
    auto entries = rules->getArray(key);
    if (!entries) {
      continue;
    }
    for (const auto &entry : *entries) {
      auto rule = entry.getAsObject();
      if (!IsInStandard(*rule, standard)) {
        continue;
      }
      if (auto required = rule->getArray("requires");
          required &&
          !llvm::all_of(*required, [&](const llvm::json::Value &key) {
            return keys.contains(key.getAsString()->str());
          })) {
        continue;
      }
      auto dir = rule->getString("dir")->str();
      auto name = rule->getString("name")->str();
      if (!loaded_rules.insert(dir + '/' + name).second) {
        continue;
      }
      out += WrapRule(*rule, is_cxx);
      if (is_cxx) {
        log() << "bounds of " << dir << '/' << name << ':';
        for (const auto &trait :
             RuleRegistry::GetBoundTraits(model, dir, name)) {
          log() << ' ' << trait;
          requirements.Load(trait);
        }
        log() << '\n';
      }
    }
  }
  log() << "requirements loaded, c++" << standard << ':';
  for (const auto &name : requirements.Names()) {
    log() << ' ' << name;
  }
  log() << '\n';
  return includes + requirements.Text() + out;
}

class RequirementInstantiator {
public:
  RequirementInstantiator(
      clang::Sema &sema, std::set<std::vector<const void *>> &instantiated,
      std::vector<const clang::FunctionDecl *> &instantiations,
      std::vector<RuleRegistry::RequirementImpl> &impls)
      : sema_(sema), ctx_(sema.Context), instantiated_(instantiated),
        instantiations_(instantiations), impls_(impls) {}

  void Instantiate(const clang::Expr *expr) {
    if (auto type = ctx_.getBaseElementType(expr->getType());
        type->isRecordType() && IsDefaultInit(expr)) {
      InstantiateTypeBounds(type, /*default_value=*/true);
    }
    InstantiateAliasRequirement(expr);
    if (!llvm::isa<clang::CallExpr, clang::CXXConstructExpr,
                   clang::CXXRewrittenBinaryOperator>(expr)) {
      return;
    }
    if (auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
      if (auto *callee = call->getDirectCallee()) {
        auto *enclosing = RuleRegistry::GetEnclosingRequirement(callee);
        if (!enclosing) {
          enclosing = RuleRegistry::GetEnclosingConcept(callee);
        }
        if (enclosing) {
          auto types = RuleRegistry::GetRequirementTypes(callee);
          types.front() =
              types.front().getNonReferenceType().getUnqualifiedType();
          InstantiateTrait(enclosing->getName(), types);
          return;
        }
      }
    }
    InstantiateBounds(expr);
  }

  void Instantiate(clang::QualType type) {
    InstantiateTypeBounds(type, /*default_value=*/false);
  }

private:
  void InstantiateAliasRequirement(const clang::Expr *expr) {
    clang::TypeSourceInfo *written = nullptr;
    if (auto *init = llvm::dyn_cast<clang::CXXScalarValueInitExpr>(expr)) {
      written = init->getTypeSourceInfo();
    } else if (auto *temporary =
                   llvm::dyn_cast<clang::CXXTemporaryObjectExpr>(expr)) {
      written = temporary->getTypeSourceInfo();
    }
    if (!written) {
      return;
    }
    auto *spec = written->getType()->getAs<clang::TemplateSpecializationType>();
    if (!spec || !spec->isTypeAlias()) {
      return;
    }
    auto *alias = spec->getTemplateName().getAsTemplateDecl();
    auto *requirement =
        alias ? RuleRegistry::GetEnclosingRequirement(alias) : nullptr;
    if (!requirement) {
      return;
    }
    std::vector<clang::QualType> types;
    for (const auto &arg : spec->template_arguments()) {
      if (arg.getKind() != clang::TemplateArgument::Type) {
        return;
      }
      types.push_back(arg.getAsType());
    }
    types.front() = types.front().getNonReferenceType().getUnqualifiedType();
    InstantiateTrait(requirement->getName(), types);
  }

  // std::array<T, N> and std::pair<T, U> are valid for a T that is not
  // DefaultConstructible, as long as no default value is built.
  void InstantiateTypeBounds(clang::QualType type, bool default_value) {
    auto [rule, bindings] = RuleRegistry::Search(ctx_, type);
    if (llvm::any_of(bindings, [&](const auto &arg) {
          return arg.getKind() == clang::TemplateArgument::Type &&
                 !sema_.isCompleteType(
                     type->getAsCXXRecordDecl()->getLocation(),
                     arg.getAsType());
        })) {
      return;
    }
    InstantiateBounds(type, default_value);
  }

  template <typename Use>
  void InstantiateBounds(Use use, bool default_value = true) {
    auto [rule, bindings] = RuleRegistry::Search(ctx_, use);
    if (!rule) {
      return;
    }
    use_ = use;
    for (const auto &bound : rule->bounds) {
      if (!default_value && bound.trait_name == "DefaultConstructible") {
        continue;
      }
      if (!RuleRegistry::GetRequirement(ctx_, bound.trait_name) &&
          !RuleRegistry::GetConcept(ctx_, bound.trait_name)) {
        continue;
      }
      if (bound.self.kind != TranslationRule::BoundArg::Kind::kGeneric &&
          !(HasType(bound.self) && llvm::all_of(bound.types, HasType))) {
        continue;
      }
      std::vector<clang::QualType> types{Type(bound.self)};
      for (const auto &arg : bound.types) {
        AppendTypes(arg, bindings, types);
      }
      bool forwards = llvm::any_of(
          bound.types, [&](const auto &arg) { return IsPack(arg, bindings); });
      InstantiateTrait(bound.trait_name, types,
                       forwards ? std::get<const clang::Expr *>(use_)
                                : nullptr);
    }
  }

  void InstantiateTrait(llvm::StringRef trait,
                        llvm::ArrayRef<clang::QualType> types,
                        const clang::Expr *call = nullptr) {
    if (auto *requirement = RuleRegistry::GetRequirement(ctx_, trait)) {
      AddImpl(InstantiateAll(requirement, types), call);
    }
    if (auto *concept_ns = RuleRegistry::GetConcept(ctx_, trait)) {
      InstantiateAll(concept_ns, types);
    }
  }

  RuleRegistry::RequirementImpl
  InstantiateAll(clang::NamespaceDecl *requirement,
                 llvm::ArrayRef<clang::QualType> types) {
    RuleRegistry::RequirementImpl impl{requirement, nullptr, types.vec(), {}};
    if (!instantiated_.insert(Key(requirement, types)).second) {
      return impl;
    }
    auto *clauses = RuleRegistry::GetOptionalClauses(requirement);
    for (auto *decl : requirement->decls()) {
      if (auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(decl)) {
        impl.methods.push_back(InstantiateFunction(requirement->getName(), tmpl,
                                                   types, /*required=*/true));
      } else if (auto *alias =
                     llvm::dyn_cast<clang::TypeAliasTemplateDecl>(decl)) {
        impl.params = alias->getTemplateParameters();
      } else if (auto *optional = llvm::dyn_cast<clang::NamespaceDecl>(decl)) {
        for (auto *nested : optional->decls()) {
          auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(nested);
          if (!tmpl) {
            continue;
          }
          auto *function = InstantiateFunction(requirement->getName(), tmpl,
                                               types, /*required=*/false);
          if (optional == clauses) {
            continue;
          }
          impl.params = tmpl->getTemplateParameters();
          if (function) {
            impl.methods.push_back(function);
          }
        }
      }
    }
    if (!impl.methods.empty()) {
      auto *method = impl.methods.front();
      impl.params = method->getPrimaryTemplate()->getTemplateParameters();
      impl.types = RuleRegistry::GetRequirementTypes(method);
    }
    return impl;
  }

  void AddImpl(RuleRegistry::RequirementImpl impl, const clang::Expr *call) {
    auto key = Key(impl.trait, impl.types);
    auto it = llvm::find_if(impls_, [&](const auto &other) {
      return Key(other.trait, other.types) == key;
    });
    if (it == impls_.end() && impl.params) {
      it = impls_.insert(it, std::move(impl));
    }
    if (it != impls_.end() && call) {
      it->calls.push_back(call);
    }
  }

  static std::vector<const void *> Key(const clang::NamespaceDecl *requirement,
                                       llvm::ArrayRef<clang::QualType> types) {
    std::vector<const void *> key{requirement};
    for (auto type : types) {
      key.push_back(type.getCanonicalType().getAsOpaquePtr());
    }
    return key;
  }

  clang::QualType GenericType(unsigned n) {
    return std::visit(
        [&](auto use) { return RuleRegistry::GetGenericType(ctx_, use, n); },
        use_);
  }

  static bool IsPack(const TranslationRule::BoundArg &arg,
                     const Matcher::Bindings &bindings) {
    return arg.kind == TranslationRule::BoundArg::Kind::kGeneric &&
           arg.generic <= bindings.size() &&
           bindings[arg.generic - 1].getKind() == clang::TemplateArgument::Pack;
  }

  static bool HasType(const TranslationRule::BoundArg &arg) {
    using Kind = TranslationRule::BoundArg::Kind;
    switch (arg.kind) {
    case Kind::kGeneric:
    case Kind::kAssoc:
      return true;
    case Kind::kTuple:
    case Kind::kProjection:
      return llvm::all_of(arg.args, HasType);
    case Kind::kPath:
      return arg.name == "OrphanRuleMarker" ||
             (arg.args.size() == 1 &&
              (arg.name == "LvalueRef" || arg.name == "RvalueRef" ||
               arg.name == "Const") &&
              HasType(arg.args[0]));
    case Kind::kOther:
      return false;
    }
    assert(0 && "a bound argument has a kind");
    return false;
  }

  void AppendTypes(const TranslationRule::BoundArg &arg,
                   const Matcher::Bindings &bindings,
                   std::vector<clang::QualType> &types) {
    if (arg.kind == TranslationRule::BoundArg::Kind::kAssoc ||
        (arg.kind == TranslationRule::BoundArg::Kind::kPath &&
         arg.name == "OrphanRuleMarker")) {
      return;
    }
    if (IsPack(arg, bindings)) {
      for (const auto &elem : bindings[arg.generic - 1].pack_elements()) {
        auto type = elem.getAsType();
        if (!type->isLValueReferenceType()) {
          type = ctx_.getRValueReferenceType(type);
        }
        types.push_back(type);
      }
      return;
    }
    if (arg.kind == TranslationRule::BoundArg::Kind::kTuple) {
      for (const auto &elem : arg.args) {
        types.push_back(Type(elem));
      }
      return;
    }
    types.push_back(Type(arg));
  }

  clang::QualType Type(const TranslationRule::BoundArg &arg) {
    using Kind = TranslationRule::BoundArg::Kind;
    switch (arg.kind) {
    case Kind::kGeneric:
      return GenericType(arg.generic);
    case Kind::kPath:
      if (arg.args.size() == 1 && arg.name == "LvalueRef") {
        return ctx_.getLValueReferenceType(Type(arg.args[0]));
      }
      if (arg.args.size() == 1 && arg.name == "RvalueRef") {
        return ctx_.getRValueReferenceType(Type(arg.args[0]));
      }
      if (arg.args.size() == 1 && arg.name == "Const") {
        return Type(arg.args[0]).withConst();
      }
      break;
    case Kind::kProjection:
      return Projection(arg);
    case Kind::kTuple:
    case Kind::kAssoc:
    case Kind::kOther:
      break;
    }
    llvm::report_fatal_error(
        llvm::Twine("a requirement bound has an argument with no C++ type: ") +
        arg.name);
  }

  clang::QualType Projection(const TranslationRule::BoundArg &arg) {
    auto *requirement = RuleRegistry::GetRequirement(ctx_, arg.trait_name);
    if (!requirement) {
      llvm::report_fatal_error(llvm::Twine("no requirement for the trait ") +
                               arg.trait_name);
    }
    clang::TypeAliasTemplateDecl *alias = nullptr;
    for (auto *found : requirement->lookup(&ctx_.Idents.get(arg.name))) {
      alias = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(found);
    }
    if (!alias) {
      llvm::report_fatal_error(llvm::Twine("the requirement ") +
                               arg.trait_name + " has no alias template " +
                               arg.name);
    }
    auto loc = alias->getLocation();
    auto self = Type(arg.args[0]);
    clang::TemplateArgumentListInfo args(loc, loc);
    args.addArgument(
        clang::TemplateArgumentLoc(clang::TemplateArgument(self),
                                   ctx_.getTrivialTypeSourceInfo(self, loc)));
    auto type = sema_.CheckTemplateIdType(
        clang::ElaboratedTypeKeyword::None, clang::TemplateName(alias), loc,
        args, /*Scope=*/nullptr, /*ForNestedNameSpecifier=*/false);
    if (type.isNull()) {
      llvm::report_fatal_error(llvm::Twine("the requirement ") +
                               arg.trait_name + "::" + arg.name +
                               " is not met by " + self.getAsString());
    }
    return type.getCanonicalType();
  }

  const clang::FunctionDecl *
  InstantiateFunction(llvm::StringRef trait, clang::FunctionTemplateDecl *tmpl,
                      llvm::ArrayRef<clang::QualType> types, bool required) {
    std::string name = (trait + "::" + tmpl->getName() + "<").str();
    for (size_t i = 0; i < types.size(); ++i) {
      name += (i ? ", " : "") + types[i].getCanonicalType().getAsString();
    }
    name += '>';
    auto loc = tmpl->getLocation();
    clang::TemplateArgumentListInfo explicit_args(loc, loc);
    for (auto type : types) {
      explicit_args.addArgument(
          clang::TemplateArgumentLoc(clang::TemplateArgument(type),
                                     ctx_.getTrivialTypeSourceInfo(type, loc)));
    }
    clang::FunctionDecl *specialization = nullptr;
    clang::sema::TemplateDeductionInfo info(loc);
    if (sema_.DeduceTemplateArguments(tmpl, &explicit_args, specialization,
                                      info) !=
        clang::TemplateDeductionResult::Success) {
      if (required) {
        llvm::report_fatal_error(llvm::Twine("the requirement is not met: ") +
                                 name);
      }
      log() << "optional clause skipped: " << name << '\n';
      return nullptr;
    }
    if (llvm::is_contained(instantiations_, specialization)) {
      return specialization;
    }
    sema_.InstantiateFunctionDefinition(loc, specialization,
                                        /*Recursive=*/true,
                                        /*DefinitionRequired=*/true);
    log() << "requirement instantiated: " << name << '\n';
    instantiations_.push_back(specialization);
    return specialization;
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  std::set<std::vector<const void *>> &instantiated_;
  std::vector<const clang::FunctionDecl *> &instantiations_;
  std::vector<RuleRegistry::RequirementImpl> &impls_;
  RuleUse use_;
};

} // namespace

static std::string NameKey(const clang::NamedDecl *decl) {
  std::vector<std::string> scopes;
  for (auto scope = decl->getDeclContext(); scope; scope = scope->getParent()) {
    if (auto ns = llvm::dyn_cast<clang::NamespaceDecl>(scope)) {
      if (!ns->isInline() && !ns->isAnonymousNamespace()) {
        scopes.push_back(ns->getNameAsString());
      }
    } else if (auto record = llvm::dyn_cast<clang::RecordDecl>(scope)) {
      scopes.push_back(record->getNameAsString());
    } else if (auto enum_decl = llvm::dyn_cast<clang::EnumDecl>(scope);
               enum_decl && enum_decl->isScoped()) {
      scopes.push_back(enum_decl->getNameAsString());
    }
  }
  std::string key;
  for (const auto &scope : scopes | std::views::reverse) {
    key += scope + '/';
  }
  return key + decl->getNameAsString();
}

std::string ClassKey(const clang::NamedDecl *decl) {
  if (auto alias = llvm::dyn_cast<clang::TypedefNameDecl>(decl)) {
    auto tag = alias->getUnderlyingType()->getAsTagDecl();
    if (!tag) {
      return {};
    }
    decl = tag;
  }
  if (auto spec =
          llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    decl = spec->getSpecializedTemplate();
  }
  if (auto tag = llvm::dyn_cast<clang::TagDecl>(decl);
      tag && !tag->getIdentifier()) {
    decl = tag->getTypedefNameForAnonDecl();
    if (!decl) {
      return {};
    }
  }
  return NameKey(decl);
}

std::string MemberName(clang::DeclarationName name) {
  if (name.getNameKind() == clang::DeclarationName::CXXConversionFunctionName) {
    return "operator";
  }
  return name.getAsString();
}

std::string MemberKey(const std::string &class_key, const std::string &name) {
  if (class_key.empty()) {
    return {};
  }
  return class_key + '/' + name;
}

std::string ConstructorKey(const std::string &class_key) {
  return MemberKey(class_key, class_key.substr(class_key.rfind('/') + 1));
}

std::string FunctionKey(const clang::FunctionDecl *decl) {
  if (decl->isDefined() && IsUserDefinedDecl(decl)) {
    return {};
  }
  if (auto method = llvm::dyn_cast<clang::CXXMethodDecl>(decl)) {
    auto class_key = ClassKey(method->getParent());
    if (llvm::isa<clang::CXXConstructorDecl>(method)) {
      return ConstructorKey(class_key);
    }
    return MemberKey(class_key, MemberName(method->getDeclName()));
  }
  return NameKey(decl);
}

std::string DeclKey(const clang::NamedDecl *decl) {
  if (auto fn = decl->getAsFunction()) {
    return FunctionKey(fn);
  }
  if (auto var = llvm::dyn_cast<clang::VarDecl>(decl);
      var && var->hasDefinition() != clang::VarDecl::DeclarationOnly &&
      IsUserDefinedDecl(var)) {
    return {};
  }
  if (auto record = llvm::dyn_cast<clang::RecordDecl>(decl->getDeclContext())) {
    return MemberKey(ClassKey(record), MemberName(decl->getDeclName()));
  }
  return NameKey(decl);
}

std::string ExprKey(clang::ASTContext &ctx, const clang::Expr *expr) {
  expr = RuleDecls::SkipImplicit(expr);
  if (auto cast = llvm::dyn_cast<clang::ExplicitCastExpr>(expr)) {
    return ExprKey(ctx, cast->getSubExpr());
  }
  expr = expr->IgnoreParenImpCasts();
  if (llvm::isa<clang::IntegerLiteral, clang::AtomicExpr>(expr) &&
      expr->getBeginLoc().isMacroID()) {
    return clang::Lexer::getImmediateMacroName(
               expr->getBeginLoc(), ctx.getSourceManager(), ctx.getLangOpts())
        .str();
  }
  if (auto call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    if (auto member = llvm::dyn_cast<clang::MemberExpr>(
            call->getCallee()->IgnoreParenImpCasts())) {
      return DeclKey(GetFoundMemberDecl(member));
    }
    if (auto callee = call->getDirectCallee()) {
      return FunctionKey(callee);
    }
    return {};
  }
  if (auto construct = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    return FunctionKey(construct->getConstructor());
  }
  if (llvm::isa<clang::InitListExpr, clang::CXXStdInitializerListExpr>(expr)) {
    if (auto record = expr->getType()->getAsRecordDecl();
        record && !IsUserDefinedDecl(record)) {
      return ConstructorKey(ClassKey(record));
    }
    return {};
  }
  if (auto member = llvm::dyn_cast<clang::MemberExpr>(expr)) {
    if (RuleDecls::GetMacroMemberBase(ctx.getSourceManager(), member)) {
      return clang::Lexer::getImmediateMacroName(member->getMemberLoc(),
                                                 ctx.getSourceManager(),
                                                 ctx.getLangOpts())
          .str();
    }
    return DeclKey(GetFoundMemberDecl(member));
  }
  if (auto ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    return DeclKey(ref->getDecl());
  }
  if (auto unary = llvm::dyn_cast<clang::UnaryOperator>(expr)) {
    return ExprKey(ctx, unary->getSubExpr());
  }
  return {};
}

std::string TypeKey(clang::QualType type) {
  if (auto decltype_type =
          llvm::dyn_cast<clang::DecltypeType>(type.getTypePtr())) {
    type = decltype_type->getUnderlyingType();
  }
  if (auto typeof_type =
          llvm::dyn_cast<clang::TypeOfExprType>(type.getTypePtr())) {
    type = typeof_type->getUnderlyingExpr()->getType();
  }
  if (auto alias = type->getAs<clang::TypedefType>();
      alias && !type.getCanonicalType()->getAsTagDecl()) {
    return DeclKey(alias->getDecl());
  }
  if (auto sugar = type->getAs<clang::PredefinedSugarType>()) {
    return sugar->getIdentifier()->getName().str();
  }
  if (auto builtin = type->getAs<clang::BuiltinType>()) {
    return builtin->getName(clang::PrintingPolicy(clang::LangOptions())).str();
  }
  if (auto tag = type->getAsTagDecl()) {
    return ClassKey(tag);
  }
  return {};
}

llvm::json::Object ReadIndex(const std::filesystem::path &path) {
  auto buf = llvm::MemoryBuffer::getFile(path.string());
  if (!buf) {
    llvm::errs() << "Missing rule index " << path.string() << '\n';
    llvm::report_fatal_error("cannot read the rule index");
  }
  auto parsed = llvm::json::parse((*buf)->getBuffer());
  if (!parsed) {
    llvm::errs() << "Failed to parse rule index: " << path.string() << ": "
                 << llvm::toString(parsed.takeError()) << '\n';
    llvm::report_fatal_error("cannot parse the rule index");
  }
  auto index = parsed->getAsObject();
  if (!index) {
    llvm::errs() << "Rule index is not an object: " << path.string() << '\n';
    llvm::report_fatal_error("cannot parse the rule index");
  }
  return std::move(*index);
}

void PragmaHandler::HandlePragma(clang::Preprocessor &PP,
                                 clang::PragmaIntroducer introducer,
                                 clang::Token &tok) {
  while (tok.isNot(clang::tok::eod)) {
    PP.Lex(tok);
  }

  auto &ctx = CI_.getASTContext();
  auto &src_mgr = ctx.getSourceManager();

  auto &sema = CI_.getSema();
  sema.PerformPendingInstantiations();

  std::unordered_set<std::string> keys;
  std::vector<RuleUse> uses;
  RuleUsageCollector collector(sema, keys, uses);
  collector.TraverseDecl(ctx.getTranslationUnitDecl());

  bool is_cxx = ctx.getLangOpts().CPlusPlus;
  auto instantiated = instantiations_.size();
  if (is_cxx && !loaded_rules_.empty()) {
    RuleRegistry::Load(sema, model_);
    RequirementInstantiator instantiator(sema, instantiated_, instantiations_,
                                         impls_);
    size_t traversed = 0;
    for (size_t i = 0;; ++i) {
      for (; traversed < instantiations_.size(); ++traversed) {
        collector.TraverseStmt(
            const_cast<clang::Stmt *>(instantiations_[traversed]->getBody()));
      }
      if (i == uses.size()) {
        break;
      }
      auto next = uses[i];
      std::visit([&](auto use) { instantiator.Instantiate(use); }, next);
    }
  }

  keys_.insert(keys.begin(), keys.end());
  auto text = BuildRulesEpilogue(keys_, ctx.getLangOpts(), model_,
                                 loaded_rules_, loaded_requirements_);
  if (text.empty() && instantiations_.size() == instantiated) {
    return;
  }
  if (is_cxx) {
    text += std::format("\n#pragma {}\n", kPragmaName);
  }
  log() << "rules loaded for this translation unit:\n" << text;
  auto rules_file = src_mgr.createFileID(
      llvm::MemoryBuffer::getMemBufferCopy(text, "<cpp2rust-rules>"),
      clang::SrcMgr::C_System);
  PP.EnterSourceFile(rules_file, nullptr, tok.getLocation());
}

} // namespace cpp2rust::RulesLoader
