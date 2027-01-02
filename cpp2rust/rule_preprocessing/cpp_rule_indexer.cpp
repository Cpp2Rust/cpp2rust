// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/TokenKinds.h>
#include <clang/Frontend/ASTUnit.h>
#include <clang/Tooling/Tooling.h>
#include <clang/Tooling/Transformer/SourceCode.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringRef.h>
#include <llvm/Support/CommandLine.h>
#include <llvm/Support/JSON.h>
#include <llvm/Support/MemoryBuffer.h>
#include <llvm/Support/raw_ostream.h>

#include <algorithm>
#include <cstdlib>
#include <filesystem>
#include <format>
#include <set>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "compat/platform_flags.h"
#include "converter/rules/rules_loader.h"

namespace fs = std::filesystem;

namespace cpp2rust {

std::string ClassOf(clang::QualType type) {
  while (type->isPointerType() || type->isReferenceType()) {
    type = type->getPointeeType();
  }
  if (auto spec = type->getAs<clang::TemplateSpecializationType>()) {
    auto decl = spec->getTemplateName().getAsTemplateDecl();
    if (decl && llvm::isa<clang::ClassTemplateDecl>(decl)) {
      return RulesLoader::ClassKey(decl);
    }
    return {};
  }
  if (auto name = type->getAs<clang::DependentNameType>()) {
    auto qualifier = name->getQualifier();
    if (qualifier.getKind() == clang::NestedNameSpecifier::Kind::Type) {
      return ClassOf(clang::QualType(qualifier.getAsType(), 0));
    }
  }
  if (auto tag = type->getAsTagDecl()) {
    return RulesLoader::ClassKey(tag);
  }
  return {};
}

void AddRequiredClasses(clang::QualType type,
                        std::unordered_set<std::string> &required) {
  if (type.isNull()) {
    return;
  }
  if (type->isPointerType() || type->isReferenceType()) {
    return AddRequiredClasses(type->getPointeeType(), required);
  }
  if (auto array = type->getAsArrayTypeUnsafe()) {
    return AddRequiredClasses(array->getElementType(), required);
  }
  if (auto fn = type->getAs<clang::FunctionType>()) {
    AddRequiredClasses(fn->getReturnType(), required);
    if (auto proto = llvm::dyn_cast<clang::FunctionProtoType>(fn)) {
      for (auto param : proto->param_types()) {
        AddRequiredClasses(param, required);
      }
    }
    return;
  }
  if (auto name = type->getAs<clang::DependentNameType>()) {
    auto qualifier = name->getQualifier();
    if (qualifier.getKind() == clang::NestedNameSpecifier::Kind::Type) {
      if (auto spec = qualifier.getAsType()
                          ->getAs<clang::TemplateSpecializationType>()) {
        for (const auto &arg : spec->template_arguments()) {
          if (arg.getKind() == clang::TemplateArgument::Type) {
            AddRequiredClasses(arg.getAsType(), required);
          }
        }
      }
    }
    return;
  }
  if (auto alias = type->getAs<clang::TypedefType>()) {
    if (auto record = llvm::dyn_cast<clang::RecordDecl>(
            alias->getDecl()->getDeclContext())) {
      if (auto key = RulesLoader::ClassKey(record); !key.empty()) {
        required.insert(key);
      }
    }
  }
  const clang::NamedDecl *decl = type->getAsTagDecl();
  if (auto spec = type->getAs<clang::TemplateSpecializationType>()) {
    for (const auto &arg : spec->template_arguments()) {
      if (arg.getKind() == clang::TemplateArgument::Type) {
        AddRequiredClasses(arg.getAsType(), required);
      }
    }
    if (auto tmpl = spec->getTemplateName().getAsTemplateDecl();
        tmpl && llvm::isa<clang::ClassTemplateDecl>(tmpl)) {
      decl = tmpl;
    }
  }
  if (!decl) {
    return;
  }
  if (auto key = RulesLoader::ClassKey(decl); !key.empty()) {
    required.insert(key);
  }
}

std::unordered_set<std::string>
RequiredClasses(const clang::Decl *rule, const clang::TypedefNameDecl *alias) {
  std::unordered_set<std::string> required;
  if (alias) {
    AddRequiredClasses(alias->getUnderlyingType(), required);
  } else if (auto fn = rule->getAsFunction()) {
    AddRequiredClasses(fn->getType(), required);
  } else if (auto var = llvm::dyn_cast<clang::VarDecl>(rule)) {
    AddRequiredClasses(var->getType(), required);
  }
  return required;
}

std::string ClassOfParameters(const clang::Decl *rule) {
  auto fn = rule->getAsFunction();
  if (!fn) {
    return {};
  }
  for (const auto *param : fn->parameters()) {
    if (auto class_key = ClassOf(param->getType()); !class_key.empty()) {
      return class_key;
    }
  }
  return {};
}

const clang::Expr *RuleExpr(const clang::Decl *decl) {
  if (auto var = llvm::dyn_cast<clang::VarDecl>(decl)) {
    return var->getInit();
  }
  auto fn = decl->getAsFunction();
  if (!fn) {
    return nullptr;
  }
  auto body = llvm::dyn_cast_or_null<clang::CompoundStmt>(fn->getBody());
  if (!body || body->size() != 1) {
    return nullptr;
  }
  auto ret = llvm::dyn_cast<clang::ReturnStmt>(body->body_front());
  return ret ? ret->getRetValue() : nullptr;
}

const clang::Expr *IgnoreImplicitAndFunctionalCast(const clang::Expr *expr) {
  expr = expr->IgnoreImplicit();
  if (auto cast = llvm::dyn_cast<clang::CXXFunctionalCastExpr>(expr)) {
    expr = cast->getSubExpr()->IgnoreImplicit();
  }
  return expr;
}

std::string DependentExprKey(const clang::Expr *expr) {
  auto member = llvm::dyn_cast<clang::CXXDependentScopeMemberExpr>(expr);
  if (auto call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    if (auto callee = call->getDirectCallee()) {
      return RulesLoader::FunctionKey(callee);
    }
    auto callee = call->getCallee()->IgnoreParenImpCasts();
    member = llvm::dyn_cast<clang::CXXDependentScopeMemberExpr>(callee);
    if (auto overloads = llvm::dyn_cast<clang::UnresolvedMemberExpr>(callee);
        overloads && overloads->decls_begin() != overloads->decls_end()) {
      return RulesLoader::DeclKey(
          (*overloads->decls_begin())->getUnderlyingDecl());
    }
    if (auto ref = llvm::dyn_cast<clang::DependentScopeDeclRefExpr>(callee)) {
      auto qualifier = ref->getQualifier();
      if (qualifier.getKind() == clang::NestedNameSpecifier::Kind::Type) {
        return RulesLoader::MemberKey(
            ClassOf(clang::QualType(qualifier.getAsType(), 0)),
            RulesLoader::MemberName(ref->getDeclName()));
      }
    }
    if (auto lookup = llvm::dyn_cast<clang::UnresolvedLookupExpr>(callee);
        lookup && !llvm::isa<clang::CXXOperatorCallExpr>(call) &&
        lookup->decls_begin() != lookup->decls_end()) {
      return RulesLoader::DeclKey(
          (*lookup->decls_begin())->getUnderlyingDecl());
    }
  }
  if (member && !member->isArrow() &&
      member->getBaseType()
          .getNonReferenceType()
          ->getAs<clang::TemplateSpecializationType>()) {
    return RulesLoader::MemberKey(ClassOf(member->getBaseType()),
                                  RulesLoader::MemberName(member->getMember()));
  }
  if (auto construct =
          llvm::dyn_cast<clang::CXXUnresolvedConstructExpr>(expr)) {
    auto class_key = ClassOf(construct->getTypeAsWritten());
    return RulesLoader::ConstructorKey(class_key);
  }
  return {};
}

std::string ExprKey(clang::ASTContext &ctx, const clang::Decl *rule) {
  auto expr = RuleExpr(rule);
  if (!expr) {
    return {};
  }
  expr = IgnoreImplicitAndFunctionalCast(expr);
  if (!expr->isTypeDependent() && !expr->isValueDependent()) {
    return RulesLoader::ExprKey(ctx, expr);
  }
  return DependentExprKey(expr);
}

std::string TypeKey(const clang::TypedefNameDecl *rule) {
  auto type = rule->getUnderlyingType();
  for (auto pointee = type;; pointee = pointee->getPointeeType()) {
    if (auto alias = pointee->getAs<clang::TypedefType>();
        alias && !pointee->isDependentType()) {
      return RulesLoader::DeclKey(alias->getDecl());
    }
    if (!pointee->isPointerType() && !pointee->isReferenceType()) {
      break;
    }
  }
  if (auto key = RulesLoader::TypeKey(type); !key.empty()) {
    return key;
  }
  while (type->isPointerType() || type->isReferenceType()) {
    type = type->getPointeeType();
  }
  if (!type->isDependentType()) {
    return RulesLoader::TypeKey(type);
  }
  return ClassOf(type);
}

void AddRule(llvm::json::Object &rules, std::string key,
             llvm::json::Value rule) {
  auto &slot = rules[llvm::json::ObjectKey(std::move(key))];
  if (!slot.getAsArray()) {
    slot = llvm::json::Array();
  }
  slot.getAsArray()->push_back(std::move(rule));
}

bool IsRequirementsNamespace(const clang::Decl *decl) {
  auto ns = llvm::dyn_cast<clang::NamespaceDecl>(decl);
  return ns && (ns->getName() == "cpp2rust_requirements" ||
                ns->getName() == "cpp2rust_concepts");
}

// How C++ passes an argument to a parameter of the type, for the
// rule-preprocessor to check that of the Rust side.
llvm::StringRef PassingOf(clang::QualType type) {
  if (auto pack = type->getAs<clang::PackExpansionType>()) {
    type = pack->getPattern();
  }
  if (type->isLValueReferenceType()) {
    return type->getPointeeType().isConstQualified() ? "const_lvalue_ref"
                                                     : "lvalue_ref";
  }
  return type->isRValueReferenceType() ? "rvalue_ref" : "value";
}

// The class of a type, or the class and the name of a member type.
std::string ClassOrMemberType(clang::QualType type) {
  type = type.getNonReferenceType();
  if (auto name = type->getAs<clang::DependentNameType>()) {
    return std::format("{}::{}", ClassOf(type),
                       name->getIdentifier()->getName().str());
  }
  if (auto alias = type->getAs<clang::TypedefType>()) {
    if (auto record = llvm::dyn_cast<clang::CXXRecordDecl>(
            alias->getDecl()->getDeclContext())) {
      return std::format("{}::{}", RulesLoader::ClassKey(record),
                         alias->getDecl()->getName().str());
    }
  }
  return ClassOf(type);
}

using TypeRules = std::unordered_map<std::string, std::vector<std::string>>;

llvm::json::Object SignatureOf(const clang::Decl *decl,
                               const TypeRules &types) {
  auto fn = decl->getAsFunction();
  auto type =
      fn ? fn->getType() : llvm::cast<clang::ValueDecl>(decl)->getType();
  if (type->isPointerType()) {
    type = type->getPointeeType();
  }
  auto proto = type->castAs<clang::FunctionProtoType>();
  llvm::json::Array params;
  for (auto param : proto->param_types()) {
    llvm::json::Object entry{{"passing", PassingOf(param)}};
    if (auto rules = types.find(ClassOrMemberType(param));
        rules != types.end()) {
      entry["types"] = llvm::json::Array(rules->second);
    }
    params.push_back(std::move(entry));
  }
  return llvm::json::Object{
      {"params", std::move(params)},
      {"returns_ref", proto->getReturnType()->isReferenceType()}};
}

void IndexRuleFile(clang::ASTContext &ctx, const std::string &dir_name,
                   llvm::json::Object &rules, llvm::json::Object &signatures) {
  auto &sm = ctx.getSourceManager();
  TypeRules types;
  for (auto *decl : ctx.getTranslationUnitDecl()->decls()) {
    if (decl->isImplicit() ||
        !sm.isInMainFile(sm.getExpansionLoc(decl->getLocation())) ||
        IsRequirementsNamespace(decl)) {
      continue;
    }
    std::string name;
    if (auto named = llvm::dyn_cast<clang::NamedDecl>(decl)) {
      name = named->getQualifiedNameAsString();
    }
    llvm::StringRef number = name;
    if (!(number.consume_front("f") || number.consume_front("t")) ||
        number.empty() || !llvm::all_of(number, llvm::isDigit)) {
      llvm::errs() << "ERROR: declaration '" << name << "' in rule dir "
                   << dir_name << " is not a rule\n";
      std::exit(EXIT_FAILURE);
    }
    if (auto fn = decl->getAsFunction()) {
      auto body = llvm::dyn_cast_or_null<clang::CompoundStmt>(fn->getBody());
      if (!body || body->size() != 1 ||
          !llvm::isa<clang::ReturnStmt>(body->body_front())) {
        llvm::errs() << "ERROR: body of rule '" << name << "' in rule dir "
                     << dir_name << " is not a single return statement\n";
        std::exit(EXIT_FAILURE);
      }
    }
    auto alias = llvm::dyn_cast<clang::TypedefNameDecl>(decl);
    if (auto tmpl = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(decl)) {
      alias = tmpl->getTemplatedDecl();
    }
    if (!alias) {
      signatures[name] = SignatureOf(decl, types);
    } else {
      types[ClassOrMemberType(alias->getUnderlyingType())].push_back(name);
    }
    auto key = alias ? TypeKey(alias) : ExprKey(ctx, decl);
    if (key.empty()) {
      key = ClassOfParameters(decl);
    }
    bool any_class = key.empty() && llvm::isa<clang::TemplateDecl>(decl);
    if (any_class) {
      key = RulesLoader::kAnyClassKey;
    }
    if (key.empty()) {
      llvm::errs() << "ERROR: cannot derive the key of rule '" << name
                   << "' in rule dir " << dir_name << '\n';
      std::exit(EXIT_FAILURE);
    }
    auto range = clang::tooling::getExtendedRange(*decl, clang::tok::semi, ctx);
    auto text = clang::tooling::getText(range, ctx).str() + '\n';
    llvm::json::Object rule{{"dir", dir_name}, {"name", name}, {"text", text}};
    if (any_class) {
      rule["requires"] = llvm::json::Array{RulesLoader::kAnyIteratorKey};
    } else if (auto required = RequiredClasses(decl, alias);
               !required.empty()) {
      rule["requires"] = llvm::json::Array(required);
    }
    AddRule(rules, key, std::move(rule));
  }
}

std::unique_ptr<clang::ASTUnit>
BuildAST(const fs::path &src_path, bool is_c,
         const std::vector<std::string> &cxx_flags) {
  auto flags = getPlatformClangBeginFlags();
  flags.push_back("-isystem" + src_path.parent_path().string());
  if (!is_c) {
    flags.push_back("-xc++");
    flags.insert(flags.end(), cxx_flags.begin(), cxx_flags.end());
  }
  auto end_flags = getPlatformClangEndFlags();
  flags.insert(flags.end(), end_flags.begin(), end_flags.end());
  auto code = llvm::MemoryBuffer::getFile(src_path.string());
  if (!code) {
    llvm::errs() << "ERROR: cannot read " << src_path.string() << '\n';
    std::exit(EXIT_FAILURE);
  }
  auto ast = clang::tooling::buildASTFromCodeWithArgs(
      (*code)->getBuffer(), flags, src_path.string(),
      is_c ? CLANG_C_COMPILER : CLANG_CXX_COMPILER);
  if (!ast || ast->getDiagnostics().hasErrorOccurred()) {
    llvm::errs() << "ERROR: cannot parse " << src_path.string() << '\n';
    std::exit(EXIT_FAILURE);
  }
  return ast;
}

void Index(const fs::path &src_path, bool is_c, const std::string &dir_name,
           const std::vector<std::string> &cxx_flags, llvm::json::Object &rules,
           llvm::json::Object &signatures) {
  auto ast = BuildAST(src_path, is_c, cxx_flags);
  IndexRuleFile(ast->getASTContext(), dir_name, rules, signatures);
}

void WriteJson(const fs::path &path, llvm::json::Object object) {
  std::error_code ec;
  llvm::raw_fd_ostream os(path.string(), ec);
  if (ec) {
    llvm::errs() << "ERROR: cannot write " << path.string() << ": "
                 << ec.message() << '\n';
    std::exit(EXIT_FAILURE);
  }
  os << llvm::json::Value(std::move(object));
}

llvm::json::Object ReadJson(const fs::path &path) {
  auto buffer = llvm::MemoryBuffer::getFile(path.string());
  if (!buffer) {
    llvm::errs() << "ERROR: cannot read " << path.string() << '\n';
    std::exit(EXIT_FAILURE);
  }
  auto parsed = llvm::json::parse((*buffer)->getBuffer());
  if (!parsed || !parsed->getAsObject()) {
    llvm::errs() << "ERROR: cannot parse " << path.string() << '\n';
    std::exit(EXIT_FAILURE);
  }
  return std::move(*parsed->getAsObject());
}

struct StandardRange {
  unsigned since = 11;
  unsigned until = 0;
};

StandardRange RuleFileStandards(const fs::path &src_path) {
  auto stem_string = src_path.stem().string();
  llvm::StringRef stem = stem_string;
  StandardRange range;
  bool valid = stem.consume_front("src");
  if (valid && stem.consume_front("_cxx")) {
    valid = !stem.consumeInteger(10, range.since);
  }
  if (valid && stem.consume_front("_until_cxx")) {
    valid = !stem.consumeInteger(10, range.until);
  }
  if (!valid || !stem.empty()) {
    llvm::errs() << "ERROR: unexpected rule file " << src_path.string() << '\n';
    std::exit(EXIT_FAILURE);
  }
  return range;
}

StandardRange RequirementFileStandards(const fs::path &src_path) {
  auto stem = src_path.stem().string();
  StandardRange range;
  auto suffix = stem.rfind("-cxx");
  if (suffix != std::string::npos && llvm::StringRef(stem)
                                         .drop_front(suffix + 4)
                                         .getAsInteger(10, range.since)) {
    llvm::errs() << "ERROR: unexpected requirement file " << src_path.string()
                 << '\n';
    std::exit(EXIT_FAILURE);
  }
  return range;
}

void MergeRules(llvm::json::Object &into, llvm::json::Object &&from) {
  for (auto &[key, entries] : from) {
    for (auto &entry : *entries.getAsArray()) {
      AddRule(into, key.str(), std::move(entry));
    }
  }
}

std::vector<fs::path> CxxRuleFiles(const fs::path &rule_dir) {
  std::vector<fs::path> cxx_srcs;
  for (const auto &entry : fs::directory_iterator(rule_dir)) {
    auto name = entry.path().filename().string();
    if (name == "src.c" || name == "src.cpp" ||
        (name.starts_with("src_") && name.ends_with(".cpp"))) {
      cxx_srcs.push_back(entry.path());
    }
  }
  std::ranges::sort(cxx_srcs);
  return cxx_srcs;
}

const clang::NamespaceDecl *EnclosingRequirement(const clang::Decl *decl) {
  for (auto *context = decl->getDeclContext(); context;
       context = context->getParent()) {
    auto ns = llvm::dyn_cast<clang::NamespaceDecl>(context);
    if (ns && IsRequirementsNamespace(
                  llvm::cast<clang::Decl>(ns->getDeclContext()))) {
      return ns;
    }
  }
  return nullptr;
}

class RequirementUses : public clang::RecursiveASTVisitor<RequirementUses> {
public:
  explicit RequirementUses(const clang::NamespaceDecl *requirement)
      : requirement_(requirement) {}

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    Add(expr->getDecl());
    return true;
  }

  bool VisitOverloadExpr(clang::OverloadExpr *expr) {
    for (auto *decl : expr->decls()) {
      Add(decl);
    }
    return true;
  }

  bool
  VisitTemplateSpecializationTypeLoc(clang::TemplateSpecializationTypeLoc loc) {
    if (auto *decl = loc.getTypePtr()->getTemplateName().getAsTemplateDecl()) {
      Add(decl);
    }
    return true;
  }

  llvm::json::Array Uses() const {
    return llvm::json::Array(
        std::vector<std::string>(uses_.begin(), uses_.end()));
  }

private:
  void Add(const clang::Decl *decl) {
    auto ns = EnclosingRequirement(decl);
    if (ns && ns != requirement_) {
      uses_.insert(ns->getName().str());
    }
  }

  const clang::NamespaceDecl *requirement_;
  std::set<std::string> uses_;
};

void IndexRequirementFile(clang::ASTContext &ctx, const fs::path &src_path,
                          const StandardRange &range,
                          llvm::json::Object &requirements) {
  auto &sm = ctx.getSourceManager();
  for (auto *decl : ctx.getTranslationUnitDecl()->decls()) {
    if (decl->isImplicit() ||
        !sm.isInMainFile(sm.getExpansionLoc(decl->getLocation()))) {
      continue;
    }
    if (!IsRequirementsNamespace(decl)) {
      continue;
    }
    for (auto *inner : llvm::cast<clang::NamespaceDecl>(decl)->decls()) {
      auto requirement = llvm::dyn_cast<clang::NamespaceDecl>(inner);
      if (!requirement || requirement->getName().empty()) {
        llvm::errs() << "ERROR: " << src_path.string()
                     << " declares something outside a requirement\n";
        std::exit(EXIT_FAILURE);
      }
      auto text = clang::tooling::getText(clang::CharSourceRange::getTokenRange(
                                              requirement->getSourceRange()),
                                          ctx)
                      .str() +
                  '\n';
      RequirementUses uses(requirement);
      uses.TraverseDecl(requirement);
      llvm::json::Object entry{
          {"namespace",
           llvm::cast<clang::NamespaceDecl>(decl)->getName().str()},
          {"text", text},
          {"since", range.since},
          {"uses", uses.Uses()}};
      if (range.until) {
        entry["until"] = range.until;
      }
      AddRule(requirements, requirement->getName().str(), std::move(entry));
    }
  }
}

void IndexDir(const fs::path &rule_dir, const fs::path &out) {
  auto dir_name = rule_dir.filename().string();
  llvm::json::Object signatures;
  llvm::json::Object c_rules;
  if (fs::exists(rule_dir / "src.c")) {
    Index(rule_dir / "src.c", /*is_c=*/true, dir_name, {}, c_rules, signatures);
  }
  llvm::json::Object cxx_rules;
  llvm::json::Object requirements;
  for (const auto &src_path : CxxRuleFiles(rule_dir)) {
    auto range = RuleFileStandards(src_path);
    auto ast = BuildAST(src_path, /*is_c=*/false,
                        {std::format("-std=c++{}", range.since)});
    llvm::json::Object rules;
    IndexRuleFile(ast->getASTContext(), dir_name, rules, signatures);
    for (auto &[key, entries] : rules) {
      for (auto &entry : *entries.getAsArray()) {
        auto &rule = *entry.getAsObject();
        rule["since"] = range.since;
        if (range.until) {
          rule["until"] = range.until;
        }
      }
    }
    MergeRules(cxx_rules, std::move(rules));
    IndexRequirementFile(ast->getASTContext(), src_path, range, requirements);
  }
  WriteJson(out, llvm::json::Object{{"signatures", std::move(signatures)},
                                    {"c", std::move(c_rules)},
                                    {"cpp", std::move(cxx_rules)},
                                    {"requirements", std::move(requirements)}});
}

void IndexRequirements(const fs::path &dir, const fs::path &out) {
  std::vector<fs::path> srcs;
  for (const auto &entry : fs::directory_iterator(dir)) {
    if (entry.path().extension() == ".cpp") {
      srcs.push_back(entry.path());
    }
  }
  std::ranges::sort(srcs);
  llvm::json::Object requirements;
  for (const auto &src_path : srcs) {
    auto range = RequirementFileStandards(src_path);
    auto ast = BuildAST(src_path, /*is_c=*/false,
                        {std::format("-std=c++{}", range.since),
                         "-Wno-pragma-once-outside-header"});
    IndexRequirementFile(ast->getASTContext(), src_path, range, requirements);
  }
  WriteJson(out, llvm::json::Object{{"c", llvm::json::Object()},
                                    {"cpp", llvm::json::Object()},
                                    {"requirements", std::move(requirements)}});
}

void MergeIndexes(const std::vector<std::string> &parts,
                  const std::vector<std::string> &common_headers,
                  const fs::path &index_dir) {
  llvm::json::Object c_rules;
  llvm::json::Object cxx_rules;
  llvm::json::Object requirements;
  for (const auto &part : parts) {
    auto json = ReadJson(part);
    MergeRules(c_rules, std::move(*json.getObject("c")));
    MergeRules(cxx_rules, std::move(*json.getObject("cpp")));
    MergeRules(requirements, std::move(*json.getObject("requirements")));
  }
  std::string common;
  for (const auto &header : common_headers) {
    common += std::format("#include \"{}\"\n", header);
  }
  fs::create_directories(index_dir);
  WriteJson(index_dir / "c.json",
            llvm::json::Object{{"common", ""}, {"rules", std::move(c_rules)}});
  WriteJson(index_dir / "cpp.json",
            llvm::json::Object{{"common", std::move(common)},
                               {"rules", std::move(cxx_rules)},
                               {"requirements", std::move(requirements)}});
}

} // namespace cpp2rust

namespace {

llvm::cl::OptionCategory cat("cpp-rule-indexer options");

llvm::cl::opt<std::string> Dir("dir", llvm::cl::desc("Rule directory to index"),
                               llvm::cl::value_desc("rule-dir"),
                               llvm::cl::cat(cat));

llvm::cl::opt<std::string>
    Requirements("requirements",
                 llvm::cl::desc("Directory of requirements to index"),
                 llvm::cl::value_desc("requirements-dir"), llvm::cl::cat(cat));

llvm::cl::list<std::string> Parts(llvm::cl::Positional,
                                  llvm::cl::desc("<indexes to merge>"),
                                  llvm::cl::ZeroOrMore, llvm::cl::cat(cat));

llvm::cl::list<std::string> CommonHeaders(
    "common-header", llvm::cl::desc("Header the C++ rules depend on"),
    llvm::cl::value_desc("header"), llvm::cl::ZeroOrMore, llvm::cl::cat(cat));

llvm::cl::opt<std::string>
    Out("o",
        llvm::cl::desc("Output part of a rule directory, or index directory"),
        llvm::cl::value_desc("path"), llvm::cl::Required, llvm::cl::cat(cat));

} // namespace

int main(int argc, char *argv[]) {
  llvm::cl::HideUnrelatedOptions(cat);
  llvm::cl::ParseCommandLineOptions(argc, argv);

  if (!Dir.empty()) {
    cpp2rust::IndexDir(Dir.getValue(), Out.getValue());
  } else if (!Requirements.empty()) {
    cpp2rust::IndexRequirements(Requirements.getValue(), Out.getValue());
  } else {
    cpp2rust::MergeIndexes({Parts.begin(), Parts.end()},
                           {CommonHeaders.begin(), CommonHeaders.end()},
                           Out.getValue());
  }
  return EXIT_SUCCESS;
}
