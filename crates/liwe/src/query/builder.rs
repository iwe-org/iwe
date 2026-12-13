use serde_yaml::{Mapping, Value};

use crate::collation::Collation;
use crate::model::Key;
use crate::query::block::{BlockPredicate, parse_block_predicate, parse_matches_source};
use crate::query::document::{
    BlockUpdate, BlockUpdateOp, CountCmp, CountOp, CountPred, DeleteOp, Expect, FieldOp, FieldPath,
    Filter, FindOp, InclusionAnchor, KeyOp, Limit, Operation, OperationKind, Projection,
    ProjectionBase, ProjectionField, ProjectionSource, PseudoField, ReferenceAnchor, Sort, SortDir,
    Update, UpdateOp, UpdateOperator, YamlType, is_operator_segment,
};
use crate::query::search::SearchSpec;
use crate::query::wire::{
    self, RawFilter, RawKeyOpMap, RawOperation, RawProjection, RawRelationalObj, RawSearch,
    RawSort, RawUpdate,
};

#[derive(Debug)]
pub enum ParseError {
    Wire(serde_yaml::Error),
    OperationFieldNotAllowed {
        kind: OperationKind,
        field: &'static str,
    },
    MissingRequiredField {
        kind: OperationKind,
        field: &'static str,
    },
    EmptyFilter,
    MixedDollarAndBare {
        path: Vec<String>,
    },
    TopLevelNotNotSupported {
        path: Vec<String>,
    },
    UnknownOperator {
        op: String,
        path: Vec<String>,
    },
    EmptyOperatorList {
        op: &'static str,
    },
    EmptyKeyPrefix,
    OperatorExpectedList {
        op: &'static str,
    },
    OperatorExpectedMapping {
        op: &'static str,
    },
    OperatorExpectedString {
        op: &'static str,
    },
    OperatorExpectedBool {
        op: &'static str,
    },
    OperatorExpectedNonNegativeInt {
        op: &'static str,
    },
    OperatorExpectedInteger {
        op: &'static str,
    },
    UnknownTypeName {
        name: String,
    },
    TypeBareYamlNull,
    InvalidProjectionValue {
        path: Vec<String>,
    },
    UnknownProjectionSource {
        selector: String,
    },
    ReservedOutputName {
        name: String,
    },
    NestedProjectionOutput {
        name: String,
    },
    ProjectAddFieldsConflict,
    InvalidSortValue {
        key: String,
        value: i64,
    },
    EmptySort,
    MultiKeySortNotSupportedV1,
    SortMissingOrder {
        key: String,
    },
    UnknownSortOption {
        key: String,
        option: String,
    },
    InvalidCollation {
        key: String,
        value: String,
    },
    NegativeLimit(i64),
    EmptyUpdate,
    UnknownUpdateOperator {
        op: String,
    },
    EmptyUpdateOperator {
        op: &'static str,
    },
    UpdateOperatorExpectedMapping {
        op: &'static str,
    },
    SetUnsetConflict {
        path: Vec<String>,
    },
    EmptyFieldPath,
    InvalidPathSegment {
        path: Vec<String>,
        reason: &'static str,
    },
    NonStringKey,
    GraphOpExpectedScalarOrMapping {
        op: &'static str,
    },
    ArrayFormRemoved {
        op: &'static str,
    },
    EmptyAnchorMapping {
        op: &'static str,
    },
    WrongBoundFamily {
        op: &'static str,
        modifier: &'static str,
    },
    DepthRangeInverted {
        op: &'static str,
        sentinel: &'static str,
    },
    InvalidCountPredicate {
        op: &'static str,
    },
    KeyOpForbidden {
        op: &'static str,
    },
    InvalidDepthValue {
        op: &'static str,
        modifier: &'static str,
    },
    UnknownBlockOperator {
        op: String,
    },
    BareKeyInBlockPredicate {
        key: String,
    },
    BlockScalarNotAllowed {
        op: &'static str,
    },
    BlockTextPredicateNotAllowed {
        op: &'static str,
    },
    BlockStructuralPredicateNotAllowed {
        op: &'static str,
    },
    WithinArgumentWithoutContents,
    InvalidRegex {
        pattern: String,
        message: String,
    },
    MatchesPatternMissing,
    UnknownBlockPayloadKey {
        op: &'static str,
        key: String,
    },
    MissingBlockPayload {
        op: &'static str,
        key: &'static str,
    },
    BlockPayloadExpectedString {
        op: &'static str,
        key: &'static str,
    },
    InvalidExpect,
    EmptySearch,
}

fn fmt_path(path: &[String]) -> String {
    path.join(".")
}

fn fmt_kind(kind: &OperationKind) -> &'static str {
    match kind {
        OperationKind::Find => "find",
        OperationKind::Count => "count",
        OperationKind::Update => "update",
        OperationKind::Delete => "delete",
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wire(e) => write!(f, "{}", e),
            Self::OperationFieldNotAllowed { kind, field } => {
                write!(
                    f,
                    "'{}' does not support the '{}' field",
                    fmt_kind(kind),
                    field
                )
            }
            Self::MissingRequiredField { kind, field } => {
                write!(f, "'{}' requires the '{}' field", fmt_kind(kind), field)
            }
            Self::EmptyFilter => write!(f, "filter expression is empty"),
            Self::MixedDollarAndBare { path } => write!(
                f,
                "cannot mix operator keys ($...) and bare keys inside a field-value mapping at '{}' \
                 (use one form: either all operators on the field, or only nested-field references)",
                fmt_path(path)
            ),
            Self::TopLevelNotNotSupported { path } => write!(
                f,
                "'$not' is not a document-level operator at '{}' \
                 (use '$nor: [filter]' for document-level negation; \
                 '$not' is only valid as a field-level operator: 'field: {{ $not: {{ $op: ... }} }}')",
                fmt_path(path)
            ),
            Self::UnknownOperator { op, path } => {
                if path.is_empty() {
                    write!(f, "unknown operator '{}'", op)
                } else {
                    write!(f, "unknown operator '{}' at '{}'", op, fmt_path(path))
                }
            }
            Self::EmptyOperatorList { op } => write!(f, "'{}' requires a non-empty list", op),
            Self::EmptyKeyPrefix => write!(
                f,
                "'$startsWith' requires a non-empty prefix; an empty prefix matches every document"
            ),
            Self::OperatorExpectedList { op } => write!(f, "'{}' expects a list", op),
            Self::OperatorExpectedMapping { op } => write!(f, "'{}' expects a mapping", op),
            Self::OperatorExpectedString { op } => write!(f, "'{}' expects a string", op),
            Self::OperatorExpectedBool { op } => write!(f, "'{}' expects a boolean", op),
            Self::OperatorExpectedNonNegativeInt { op } => {
                write!(f, "'{}' expects a non-negative integer", op)
            }
            Self::OperatorExpectedInteger { op } => write!(f, "'{}' expects an integer", op),
            Self::UnknownTypeName { name } => write!(f, "unknown type name '{}'", name),
            Self::TypeBareYamlNull => {
                write!(
                    f,
                    "$type value must be a quoted string (bare null/~ is ambiguous)"
                )
            }
            Self::InvalidProjectionValue { path } => {
                write!(f, "invalid projection value at '{}'", fmt_path(path))
            }
            Self::UnknownProjectionSource { selector } => {
                write!(
                    f,
                    "unknown projection source '{}'; frontmatter fields are bare names \
                     (write '{}', not '{}')",
                    selector,
                    selector.trim_start_matches('$'),
                    selector
                )
            }
            Self::ReservedOutputName { name } => {
                write!(f, "projection output name '{}' is reserved", name)
            }
            Self::NestedProjectionOutput { name } => {
                write!(f, "projection output name '{}' must not contain '.'", name)
            }
            Self::ProjectAddFieldsConflict => {
                write!(
                    f,
                    "cannot use both 'project' and 'addFields' in the same operation"
                )
            }
            Self::InvalidSortValue { key, value } => {
                write!(
                    f,
                    "sort value for '{}' must be 1 (asc) or -1 (desc), got {}",
                    key, value
                )
            }
            Self::EmptySort => write!(f, "sort expression is empty"),
            Self::MultiKeySortNotSupportedV1 => {
                write!(f, "multi-key sort is not yet supported")
            }
            Self::SortMissingOrder { key } => {
                write!(
                    f,
                    "sort for '{}' must set 'order' to 1 (asc) or -1 (desc)",
                    key
                )
            }
            Self::UnknownSortOption { key, option } => {
                write!(
                    f,
                    "sort for '{}' has unknown option '{}' (expected 'order' or 'collation')",
                    key, option
                )
            }
            Self::InvalidCollation { key, value } => {
                write!(
                    f,
                    "sort collation for '{}' must be 'binary' or a locale tag such as 'sv-SE', got '{}'",
                    key, value
                )
            }
            Self::NegativeLimit(n) => write!(f, "limit must be non-negative, got {}", n),
            Self::EmptyUpdate => write!(f, "update expression is empty"),
            Self::UnknownUpdateOperator { op } => write!(f, "unknown update operator '{}'", op),
            Self::EmptyUpdateOperator { op } => {
                write!(f, "update operator '{}' requires at least one field", op)
            }
            Self::UpdateOperatorExpectedMapping { op } => {
                write!(f, "update operator '{}' expects a mapping", op)
            }
            Self::SetUnsetConflict { path } => {
                write!(
                    f,
                    "field '{}' appears in both $set and $unset",
                    fmt_path(path)
                )
            }
            Self::EmptyFieldPath => write!(f, "field path is empty"),
            Self::InvalidPathSegment { path, reason } => {
                write!(
                    f,
                    "invalid path segment in '{}': {}",
                    fmt_path(path),
                    reason
                )
            }
            Self::NonStringKey => write!(f, "mapping keys must be strings"),
            Self::GraphOpExpectedScalarOrMapping { op } => {
                write!(f, "'{}' expects a scalar or mapping value", op)
            }
            Self::ArrayFormRemoved { op } => {
                write!(
                    f,
                    "array form for '{}' is no longer supported; use a mapping",
                    op
                )
            }
            Self::EmptyAnchorMapping { op } => {
                write!(f, "'{}' mapping must not be empty", op)
            }
            Self::WrongBoundFamily { op, modifier } => {
                write!(f, "'{}' does not accept the '{}' modifier", op, modifier)
            }
            Self::DepthRangeInverted { op, sentinel } => write!(
                f,
                "'{}' has an inverted range (min > max); use '{}: 0' for an unbounded upper bound",
                op, sentinel
            ),
            Self::InvalidCountPredicate { op } => write!(
                f,
                "'{}' expects a non-negative integer or a mapping of count comparisons ($eq, $ne, $gt, $gte, $lt, $lte)",
                op
            ),
            Self::KeyOpForbidden { op } => {
                write!(
                    f,
                    "'{}' expects a key, or exactly one of '$eq', '$ne', '$in', '$nin', \
                     '$startsWith' with a string operand",
                    op
                )
            }
            Self::InvalidDepthValue { op, modifier } => {
                write!(
                    f,
                    "'{}' has an invalid '{}' value; expected a non-negative integer",
                    op, modifier
                )
            }
            Self::UnknownBlockOperator { op } => {
                write!(f, "unknown block operator '{}'", op)
            }
            Self::BareKeyInBlockPredicate { key } => {
                write!(f, "bare key '{}' is not allowed in a block predicate", key)
            }
            Self::BlockScalarNotAllowed { op } => {
                write!(f, "'{}' does not accept a scalar shorthand", op)
            }
            Self::BlockTextPredicateNotAllowed { op } => {
                write!(
                    f,
                    "'{}' argument does not accept text predicates ($text, $matches)",
                    op
                )
            }
            Self::BlockStructuralPredicateNotAllowed { op } => {
                write!(
                    f,
                    "'{}' argument accepts only text predicates ($text, $matches, $and, $or, $nor)",
                    op
                )
            }
            Self::WithinArgumentWithoutContents => {
                write!(
                    f,
                    "'$within' expects a content-carrying argument: {{}}, or a predicate containing $section, $quote, or $list"
                )
            }
            Self::InvalidRegex { pattern, message } => {
                write!(f, "invalid regex '{}': {}", pattern, message)
            }
            Self::MatchesPatternMissing => {
                write!(f, "'$matches' mapping requires a 'pattern' key")
            }
            Self::UnknownBlockPayloadKey { op, key } => {
                write!(f, "unknown key '{}' in '{}'", key, op)
            }
            Self::MissingBlockPayload { op, key } => {
                write!(f, "'{}' requires the '{}' key", op, key)
            }
            Self::BlockPayloadExpectedString { op, key } => {
                write!(f, "'{}' key '{}' expects a string", op, key)
            }
            Self::InvalidExpect => write!(
                f,
                "'expect' must be a non-negative integer or a mapping of 'min' / 'max'"
            ),
            Self::EmptySearch => write!(f, "'search' requires at least one of 'lexical' / 'fuzzy'"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_operation(yaml: &str, kind: OperationKind) -> Result<Operation, ParseError> {
    let raw = wire::parse(yaml).map_err(ParseError::Wire)?;
    match kind {
        OperationKind::Find => Ok(Operation::Find(build_find(raw)?)),
        OperationKind::Count => Ok(Operation::Count(build_count(raw)?)),
        OperationKind::Update => Ok(Operation::Update(build_update(raw)?)),
        OperationKind::Delete => Ok(Operation::Delete(build_delete(raw)?)),
    }
}

pub fn parse_filter_expression(expr: &str) -> Result<Filter, ParseError> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Ok(Filter::And(Vec::new()));
    }
    let mapping = parse_to_mapping(trimmed)
        .or_else(|_| parse_to_mapping(&format!("{{{}}}", trimmed)))
        .map_err(ParseError::Wire)?;
    build_filter_at(mapping, &[])
}

pub fn parse_filter_mapping(mapping: Mapping) -> Result<Filter, ParseError> {
    build_filter_at(mapping, &[])
}

fn parse_to_mapping(yaml: &str) -> Result<Mapping, serde_yaml::Error> {
    let value: Value = serde_yaml::from_str(yaml)?;
    match value {
        Value::Mapping(m) => Ok(m),
        Value::Null => Ok(Mapping::new()),
        _ => serde_yaml::from_str::<Mapping>(yaml),
    }
}

fn build_find(raw: RawOperation) -> Result<FindOp, ParseError> {
    if raw.update.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Find,
            field: "update",
        });
    }
    if raw.expect.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Find,
            field: "expect",
        });
    }
    if raw.project.is_some() && raw.add_fields.is_some() {
        return Err(ParseError::ProjectAddFieldsConflict);
    }
    let project = if let Some(p) = raw.project {
        build_projection(p, ProjectionBase::Empty)?
    } else if let Some(a) = raw.add_fields {
        build_projection(a, ProjectionBase::Document)?
    } else {
        Projection::default()
    };
    Ok(FindOp {
        filter: raw.filter.map(build_filter).transpose()?,
        search: raw.search.map(build_search).transpose()?,
        project,
        sort: raw.sort.map(build_sort).transpose()?,
        limit: raw.limit.map(build_limit).transpose()?,
    })
}

fn build_search(raw: RawSearch) -> Result<SearchSpec, ParseError> {
    if raw.lexical.is_none() && raw.fuzzy.is_none() {
        return Err(ParseError::EmptySearch);
    }
    Ok(SearchSpec::new(raw.lexical, raw.fuzzy))
}

fn build_count(raw: RawOperation) -> Result<CountOp, ParseError> {
    if raw.project.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Count,
            field: "project",
        });
    }
    if raw.add_fields.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Count,
            field: "addFields",
        });
    }
    if raw.update.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Count,
            field: "update",
        });
    }
    if raw.search.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Count,
            field: "search",
        });
    }
    if raw.expect.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Count,
            field: "expect",
        });
    }
    Ok(CountOp {
        filter: raw.filter.map(build_filter).transpose()?,
        sort: raw.sort.map(build_sort).transpose()?,
        limit: raw.limit.map(build_limit).transpose()?,
    })
}

fn build_update(raw: RawOperation) -> Result<UpdateOp, ParseError> {
    if raw.project.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Update,
            field: "project",
        });
    }
    if raw.add_fields.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Update,
            field: "addFields",
        });
    }
    if raw.search.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Update,
            field: "search",
        });
    }
    let filter = raw
        .filter
        .ok_or(ParseError::MissingRequiredField {
            kind: OperationKind::Update,
            field: "filter",
        })
        .and_then(build_filter)?;
    let update = raw
        .update
        .ok_or(ParseError::MissingRequiredField {
            kind: OperationKind::Update,
            field: "update",
        })
        .and_then(build_update_doc)?;
    Ok(UpdateOp {
        filter,
        sort: raw.sort.map(build_sort).transpose()?,
        limit: raw.limit.map(build_limit).transpose()?,
        expect: raw.expect.as_ref().map(parse_expect).transpose()?,
        update,
    })
}

fn build_delete(raw: RawOperation) -> Result<DeleteOp, ParseError> {
    if raw.project.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Delete,
            field: "project",
        });
    }
    if raw.add_fields.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Delete,
            field: "addFields",
        });
    }
    if raw.update.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Delete,
            field: "update",
        });
    }
    if raw.search.is_some() {
        return Err(ParseError::OperationFieldNotAllowed {
            kind: OperationKind::Delete,
            field: "search",
        });
    }
    let filter = raw
        .filter
        .ok_or(ParseError::MissingRequiredField {
            kind: OperationKind::Delete,
            field: "filter",
        })
        .and_then(build_filter)?;
    Ok(DeleteOp {
        filter,
        sort: raw.sort.map(build_sort).transpose()?,
        limit: raw.limit.map(build_limit).transpose()?,
        expect: raw.expect.as_ref().map(parse_expect).transpose()?,
    })
}

fn build_filter(raw: RawFilter) -> Result<Filter, ParseError> {
    build_filter_at(raw.0, &[])
}

fn build_filter_at(map: Mapping, path: &[String]) -> Result<Filter, ParseError> {
    if map.is_empty() {
        return Ok(Filter::And(Vec::new()));
    }

    let (dollar_keys, bare_keys) = classify_keys(&map)?;

    let mut clauses: Vec<Filter> = Vec::with_capacity(dollar_keys.len() + bare_keys.len());

    for op in dollar_keys {
        let value = &map[Value::String(op.clone())];
        clauses.push(build_filter_op(&op, value, path)?);
    }

    for key_str in bare_keys {
        let segments: Vec<String> = if key_str.contains('.') {
            key_str.split('.').map(|s| s.to_string()).collect()
        } else {
            vec![key_str.clone()]
        };
        check_path_segments(&segments)?;
        let mut child_path = path.to_vec();
        child_path.extend(segments.iter().cloned());
        let value = map[Value::String(key_str.clone())].clone();
        clauses.push(build_field_clause(&segments, value, &child_path)?);
    }

    if clauses.len() == 1 {
        Ok(clauses.into_iter().next().unwrap())
    } else {
        Ok(Filter::And(clauses))
    }
}

fn classify_keys(map: &Mapping) -> Result<(Vec<String>, Vec<String>), ParseError> {
    let mut dollar = Vec::new();
    let mut bare = Vec::new();
    for (k, _) in map {
        let s = k.as_str().ok_or(ParseError::NonStringKey)?.to_string();
        if s.starts_with('$') {
            dollar.push(s);
        } else {
            bare.push(s);
        }
    }
    Ok((dollar, bare))
}

fn build_filter_op(op: &str, value: &Value, path: &[String]) -> Result<Filter, ParseError> {
    match op {
        "$and" => Ok(Filter::And(parse_filter_list(value, "$and", path)?)),
        "$or" => Ok(Filter::Or(parse_filter_list(value, "$or", path)?)),
        "$nor" => Ok(Filter::Nor(parse_filter_list(value, "$nor", path)?)),
        "$not" => Err(ParseError::TopLevelNotNotSupported {
            path: path.to_vec(),
        }),
        "$key" => Ok(Filter::Key(parse_key_op(value, "$key")?)),
        "$content" => Ok(Filter::Content(parse_block_predicate(value, "$content")?)),
        "$includes" => Ok(Filter::Includes(Box::new(parse_inclusion_arg(
            value,
            "$includes",
        )?))),
        "$includedBy" => Ok(Filter::IncludedBy(Box::new(parse_inclusion_arg(
            value,
            "$includedBy",
        )?))),
        "$references" => Ok(Filter::References(Box::new(parse_reference_arg(
            value,
            "$references",
        )?))),
        "$referencedBy" => Ok(Filter::ReferencedBy(Box::new(parse_reference_arg(
            value,
            "$referencedBy",
        )?))),
        other => Err(ParseError::UnknownOperator {
            op: other.to_string(),
            path: path.to_vec(),
        }),
    }
}

fn parse_filter_list(
    value: &Value,
    op: &'static str,
    path: &[String],
) -> Result<Vec<Filter>, ParseError> {
    let list = value
        .as_sequence()
        .ok_or(ParseError::OperatorExpectedList { op })?;
    if list.is_empty() {
        return Err(ParseError::EmptyOperatorList { op });
    }
    list.iter()
        .map(|elem| {
            let m = elem
                .as_mapping()
                .ok_or(ParseError::OperatorExpectedMapping { op })?
                .clone();
            build_filter_at(m, path)
        })
        .collect()
}

fn static_op_name(op: &str) -> &'static str {
    match op {
        "$and" => "$and",
        "$or" => "$or",
        "$not" => "$not",
        "$eq" => "$eq",
        "$ne" => "$ne",
        "$gt" => "$gt",
        "$gte" => "$gte",
        "$lt" => "$lt",
        "$lte" => "$lte",
        "$in" => "$in",
        "$nin" => "$nin",
        "$exists" => "$exists",
        "$type" => "$type",
        "$all" => "$all",
        "$size" => "$size",
        "$set" => "$set",
        "$unset" => "$unset",
        _ => "<operator>",
    }
}

fn build_field_clause(
    segments: &[String],
    value: Value,
    path: &[String],
) -> Result<Filter, ParseError> {
    match value {
        Value::Mapping(map) if map.is_empty() => Ok(Filter::Field {
            path: FieldPath(segments.to_vec()),
            op: FieldOp::Eq(Value::Mapping(map)),
        }),
        Value::Mapping(map) => {
            let (dollar_keys, bare_keys) = classify_keys(&map)?;
            if !dollar_keys.is_empty() && !bare_keys.is_empty() {
                return Err(ParseError::MixedDollarAndBare {
                    path: path.to_vec(),
                });
            }

            if !dollar_keys.is_empty() {
                let mut ops = Vec::with_capacity(dollar_keys.len());
                for op in dollar_keys {
                    let v = map[Value::String(op.clone())].clone();
                    let field_op = build_field_op(&op, v, path)?;
                    ops.push(Filter::Field {
                        path: FieldPath(segments.to_vec()),
                        op: field_op,
                    });
                }
                if ops.len() == 1 {
                    Ok(ops.into_iter().next().unwrap())
                } else {
                    Ok(Filter::And(ops))
                }
            } else {
                build_nested_field(segments, &map, path)
            }
        }
        other => Ok(Filter::Field {
            path: FieldPath(segments.to_vec()),
            op: FieldOp::Eq(other),
        }),
    }
}

fn build_nested_field(
    parent: &[String],
    map: &Mapping,
    path: &[String],
) -> Result<Filter, ParseError> {
    let mut sub = Vec::with_capacity(map.len());
    for (k, v) in map {
        let key_str = k.as_str().ok_or(ParseError::NonStringKey)?;
        let child_segments: Vec<String> = if key_str.contains('.') {
            let mut s = parent.to_vec();
            s.extend(key_str.split('.').map(|s| s.to_string()));
            s
        } else {
            let mut s = parent.to_vec();
            s.push(key_str.to_string());
            s
        };
        check_path_segments(&child_segments)?;
        let mut child_path = path.to_vec();
        for seg in child_segments.iter().skip(parent.len()) {
            child_path.push(seg.clone());
        }
        sub.push(build_field_clause(&child_segments, v.clone(), &child_path)?);
    }
    if sub.len() == 1 {
        Ok(sub.into_iter().next().unwrap())
    } else {
        Ok(Filter::And(sub))
    }
}

fn build_field_op(op: &str, value: Value, path: &[String]) -> Result<FieldOp, ParseError> {
    match op {
        "$eq" => Ok(FieldOp::Eq(value)),
        "$ne" => Ok(FieldOp::Ne(value)),
        "$gt" => Ok(FieldOp::Gt(value)),
        "$gte" => Ok(FieldOp::Gte(value)),
        "$lt" => Ok(FieldOp::Lt(value)),
        "$lte" => Ok(FieldOp::Lte(value)),
        "$in" | "$nin" | "$all" => {
            let list = value
                .as_sequence()
                .ok_or(ParseError::OperatorExpectedList {
                    op: static_op_name(op),
                })?
                .clone();
            if list.is_empty() {
                return Err(ParseError::EmptyOperatorList {
                    op: static_op_name(op),
                });
            }
            match op {
                "$in" => Ok(FieldOp::In(list)),
                "$nin" => Ok(FieldOp::Nin(list)),
                "$all" => Ok(FieldOp::All(list)),
                _ => unreachable!(),
            }
        }
        "$exists" => match value {
            Value::Bool(b) => Ok(FieldOp::Exists(b)),
            _ => Err(ParseError::OperatorExpectedBool { op: "$exists" }),
        },
        "$type" => {
            let names: Vec<String> = match value {
                Value::Null => return Err(ParseError::TypeBareYamlNull),
                Value::String(s) => vec![s],
                Value::Sequence(seq) => {
                    if seq.is_empty() {
                        return Err(ParseError::EmptyOperatorList { op: "$type" });
                    }
                    let mut out = Vec::with_capacity(seq.len());
                    for v in seq {
                        if matches!(v, Value::Null) {
                            return Err(ParseError::TypeBareYamlNull);
                        }
                        out.push(
                            v.as_str()
                                .ok_or(ParseError::OperatorExpectedString { op: "$type" })?
                                .to_string(),
                        );
                    }
                    out
                }
                _ => return Err(ParseError::OperatorExpectedString { op: "$type" }),
            };
            let mut types = Vec::with_capacity(names.len());
            for n in names {
                types.push(parse_type_name(&n)?);
            }
            Ok(FieldOp::Type(types))
        }
        "$size" => Ok(FieldOp::Size(parse_count_pred(&value, "$size")?)),
        "$not" => {
            let m = value
                .as_mapping()
                .ok_or(ParseError::OperatorExpectedMapping { op: "$not" })?
                .clone();
            if m.is_empty() {
                return Err(ParseError::OperatorExpectedMapping { op: "$not" });
            }

            let (dollar_keys, bare_keys) = classify_keys(&m)?;
            if !bare_keys.is_empty() {
                return Err(ParseError::MixedDollarAndBare {
                    path: path.to_vec(),
                });
            }

            let mut inner_ops = Vec::with_capacity(dollar_keys.len());
            for inner_op in dollar_keys {
                let v = m[Value::String(inner_op.clone())].clone();
                inner_ops.push(build_field_op(&inner_op, v, path)?);
            }
            let inner = if inner_ops.len() == 1 {
                inner_ops.into_iter().next().unwrap()
            } else {
                FieldOp::And(inner_ops)
            };
            Ok(FieldOp::Not(Box::new(inner)))
        }
        other => Err(ParseError::UnknownOperator {
            op: other.to_string(),
            path: path.to_vec(),
        }),
    }
}

fn parse_type_name(name: &str) -> Result<YamlType, ParseError> {
    match name {
        "string" => Ok(YamlType::String),
        "number" => Ok(YamlType::Number),
        "boolean" => Ok(YamlType::Boolean),
        "null" => Ok(YamlType::Null),
        "array" => Ok(YamlType::Array),
        "object" => Ok(YamlType::Object),
        "date" => Ok(YamlType::Date),
        "datetime" => Ok(YamlType::Datetime),
        _ => Err(ParseError::UnknownTypeName {
            name: name.to_string(),
        }),
    }
}

pub fn build_projection(
    raw: RawProjection,
    base: ProjectionBase,
) -> Result<Projection, ParseError> {
    if base == ProjectionBase::Empty && has_block_predicate_key(&raw.0) {
        let pred = parse_block_predicate(&Value::Mapping(raw.0), "project")?;
        return Ok(Projection {
            fields: vec![
                ProjectionField {
                    output: "key".to_string(),
                    source: ProjectionSource::Pseudo(PseudoField::Key),
                },
                ProjectionField {
                    output: "content".to_string(),
                    source: ProjectionSource::ContentBlocks(pred),
                },
            ],
            base,
        });
    }
    let mut fields: Vec<ProjectionField> = Vec::new();
    for (k, v) in &raw.0 {
        let output = k.as_str().ok_or(ParseError::NonStringKey)?.to_string();
        check_output_name(&output)?;
        let source = build_projection_source(&output, v)?;
        fields.push(ProjectionField { output, source });
    }
    Ok(Projection { fields, base })
}

fn has_block_predicate_key(map: &Mapping) -> bool {
    map.iter()
        .any(|(k, _)| matches!(k.as_str(), Some(s) if s.starts_with('$')))
}

fn check_output_name(name: &str) -> Result<(), ParseError> {
    if name.is_empty() {
        return Err(ParseError::EmptyFieldPath);
    }
    if name.chars().any(|c| c.is_whitespace()) {
        return Err(ParseError::InvalidPathSegment {
            path: vec![name.to_string()],
            reason: "segment contains whitespace",
        });
    }
    if name.chars().any(|c| c.is_control()) {
        return Err(ParseError::InvalidPathSegment {
            path: vec![name.to_string()],
            reason: "segment contains a control character",
        });
    }
    if is_operator_segment(name) {
        return Err(ParseError::ReservedOutputName {
            name: name.to_string(),
        });
    }
    if name.contains('.') {
        return Err(ParseError::NestedProjectionOutput {
            name: name.to_string(),
        });
    }
    Ok(())
}

fn build_projection_source(output: &str, v: &Value) -> Result<ProjectionSource, ParseError> {
    match v {
        Value::Number(n) if n.as_i64() == Some(1) => {
            Ok(ProjectionSource::Frontmatter(FieldPath(vec![
                output.to_string(),
            ])))
        }
        Value::Bool(true) => Ok(ProjectionSource::Frontmatter(FieldPath(vec![
            output.to_string(),
        ]))),
        Value::Null => Ok(ProjectionSource::Frontmatter(FieldPath(vec![
            output.to_string(),
        ]))),
        Value::String(s) => {
            if s == "$blocks" {
                return Ok(ProjectionSource::Blocks(BlockPredicate::empty()));
            }
            if let Some(stripped) = s.strip_prefix('$') {
                let selector = format!("${}", stripped);
                if let Some(pf) = PseudoField::from_selector(&selector) {
                    Ok(ProjectionSource::Pseudo(pf))
                } else {
                    Err(ParseError::UnknownProjectionSource { selector })
                }
            } else {
                let segments: Vec<String> = s.split('.').map(|p| p.to_string()).collect();
                check_path_segments(&segments)?;
                Ok(ProjectionSource::Frontmatter(FieldPath(segments)))
            }
        }
        Value::Mapping(m) => {
            if m.len() != 1 {
                return Err(ParseError::InvalidProjectionValue {
                    path: vec![output.to_string()],
                });
            }
            let (k, v) = m.iter().next().unwrap();
            let selector = k.as_str().ok_or(ParseError::NonStringKey)?;
            match selector {
                "$content" => {
                    let pred = parse_block_predicate(v, "$content")?;
                    if pred.is_empty() {
                        Ok(ProjectionSource::Pseudo(PseudoField::Content))
                    } else {
                        Ok(ProjectionSource::ContentBlocks(pred))
                    }
                }
                "$blocks" => Ok(ProjectionSource::Blocks(parse_block_predicate(
                    v, "$blocks",
                )?)),
                "$matches" => Ok(ProjectionSource::Matches(parse_matches_source(v)?)),
                s if s.starts_with('$') => Err(ParseError::UnknownProjectionSource {
                    selector: s.to_string(),
                }),
                _ => Err(ParseError::InvalidProjectionValue {
                    path: vec![output.to_string()],
                }),
            }
        }
        _ => Err(ParseError::InvalidProjectionValue {
            path: vec![output.to_string()],
        }),
    }
}

fn build_sort(raw: RawSort) -> Result<Sort, ParseError> {
    let map = raw.0;
    if map.is_empty() {
        return Err(ParseError::EmptySort);
    }
    if map.len() > 1 {
        return Err(ParseError::MultiKeySortNotSupportedV1);
    }
    let (k, v) = map.into_iter().next().unwrap();
    let key_str = k.as_str().ok_or(ParseError::NonStringKey)?.to_string();
    let (dir, collation) = match v {
        Value::Mapping(options) => build_sort_options(&key_str, options)?,
        other => (build_sort_dir(&key_str, &other)?, None),
    };
    let path = if key_str.contains('.') {
        FieldPath::from_dotted(&key_str)
    } else {
        FieldPath(vec![key_str])
    };
    check_path_segments(&path.0)?;
    Ok(Sort {
        key: path,
        dir,
        collation,
    })
}

fn build_sort_options(
    key: &str,
    options: Mapping,
) -> Result<(SortDir, Option<Collation>), ParseError> {
    let mut dir = None;
    let mut collation = None;
    for (name, value) in options {
        match name.as_str() {
            Some("order") => dir = Some(build_sort_dir(key, &value)?),
            Some("collation") => {
                let parsed = value.as_str().and_then(Collation::parse);
                collation = Some(parsed.ok_or_else(|| ParseError::InvalidCollation {
                    key: key.to_string(),
                    value: yaml_scalar_text(&value),
                })?);
            }
            Some(other) => {
                return Err(ParseError::UnknownSortOption {
                    key: key.to_string(),
                    option: other.to_string(),
                });
            }
            None => return Err(ParseError::NonStringKey),
        }
    }
    let dir = dir.ok_or_else(|| ParseError::SortMissingOrder {
        key: key.to_string(),
    })?;
    Ok((dir, collation))
}

fn yaml_scalar_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => serde_yaml::to_string(other)
            .unwrap_or_default()
            .trim_end()
            .to_string(),
    }
}

fn build_sort_dir(key: &str, value: &Value) -> Result<SortDir, ParseError> {
    let dir_int = match value {
        Value::Number(n) => n.as_i64().ok_or(ParseError::InvalidSortValue {
            key: key.to_string(),
            value: 0,
        })?,
        _ => {
            return Err(ParseError::InvalidSortValue {
                key: key.to_string(),
                value: 0,
            });
        }
    };
    match dir_int {
        1 => Ok(SortDir::Asc),
        -1 => Ok(SortDir::Desc),
        other => Err(ParseError::InvalidSortValue {
            key: key.to_string(),
            value: other,
        }),
    }
}

fn build_limit(raw: i64) -> Result<Limit, ParseError> {
    if raw < 0 {
        Err(ParseError::NegativeLimit(raw))
    } else {
        Ok(Limit(raw as u64))
    }
}

pub fn build_update_doc(raw: RawUpdate) -> Result<Update, ParseError> {
    let map = raw.0;
    if map.is_empty() {
        return Err(ParseError::EmptyUpdate);
    }
    let mut operators: Vec<UpdateOperator> = Vec::new();
    let mut block_ops: Vec<BlockUpdate> = Vec::new();
    for (k, v) in &map {
        let key = k.as_str().ok_or(ParseError::NonStringKey)?;
        match key {
            "$set" => {
                let set = v
                    .as_mapping()
                    .ok_or(ParseError::UpdateOperatorExpectedMapping { op: "$set" })?;
                if set.is_empty() {
                    return Err(ParseError::EmptyUpdateOperator { op: "$set" });
                }
                walk_update_set(set, &[], &mut operators)?;
            }
            "$unset" => {
                let unset = v
                    .as_mapping()
                    .ok_or(ParseError::UpdateOperatorExpectedMapping { op: "$unset" })?;
                if unset.is_empty() {
                    return Err(ParseError::EmptyUpdateOperator { op: "$unset" });
                }
                walk_update_unset(unset, &[], &mut operators)?;
            }
            "$replace" | "$replaceText" | "$insertBefore" | "$insertAfter" | "$append"
            | "$delete" => {
                block_ops.push(build_block_update(key, v)?);
            }
            other => {
                return Err(ParseError::UnknownUpdateOperator {
                    op: other.to_string(),
                });
            }
        }
    }
    if operators.is_empty() && block_ops.is_empty() {
        return Err(ParseError::EmptyUpdate);
    }
    check_update_conflicts(&operators)?;
    Ok(Update {
        operators,
        block_ops,
    })
}

fn block_op_static_name(key: &str) -> &'static str {
    match key {
        "$replace" => "$replace",
        "$replaceText" => "$replaceText",
        "$insertBefore" => "$insertBefore",
        "$insertAfter" => "$insertAfter",
        "$append" => "$append",
        "$delete" => "$delete",
        _ => unreachable!("only block operator keys reach here"),
    }
}

fn build_block_update(key: &str, value: &Value) -> Result<BlockUpdate, ParseError> {
    let op = block_op_static_name(key);
    let map = value
        .as_mapping()
        .ok_or(ParseError::UpdateOperatorExpectedMapping { op })?;

    let mut pred_map = Mapping::new();
    let mut content: Option<String> = None;
    let mut from: Option<String> = None;
    let mut to: Option<String> = None;
    let mut expect: Option<Expect> = None;

    for (k, v) in map {
        let field = k.as_str().ok_or(ParseError::NonStringKey)?;
        if let Some(stripped) = field.strip_prefix('$') {
            let _ = stripped;
            pred_map.insert(k.clone(), v.clone());
            continue;
        }
        match field {
            "content"
                if matches!(
                    op,
                    "$replace" | "$insertBefore" | "$insertAfter" | "$append"
                ) =>
            {
                content = Some(payload_string(v, op, "content")?);
            }
            "from" if op == "$replaceText" => {
                from = Some(payload_string(v, op, "from")?);
            }
            "to" if op == "$replaceText" => {
                to = Some(payload_string(v, op, "to")?);
            }
            "expect" => {
                expect = Some(parse_expect(v)?);
            }
            other => {
                return Err(ParseError::UnknownBlockPayloadKey {
                    op,
                    key: other.to_string(),
                });
            }
        }
    }

    let selector = parse_block_predicate(&Value::Mapping(pred_map), op)?;

    let block_op = match op {
        "$replace" => BlockUpdateOp::Replace {
            content: require_payload(content, op, "content")?,
        },
        "$replaceText" => BlockUpdateOp::ReplaceText {
            from,
            to: require_payload(to, op, "to")?,
        },
        "$insertBefore" => BlockUpdateOp::InsertBefore {
            content: require_payload(content, op, "content")?,
        },
        "$insertAfter" => BlockUpdateOp::InsertAfter {
            content: require_payload(content, op, "content")?,
        },
        "$append" => BlockUpdateOp::Append {
            content: require_payload(content, op, "content")?,
        },
        "$delete" => BlockUpdateOp::Delete,
        _ => unreachable!(),
    };

    Ok(BlockUpdate {
        selector,
        op: block_op,
        expect,
    })
}

fn payload_string(
    value: &Value,
    op: &'static str,
    key: &'static str,
) -> Result<String, ParseError> {
    match value {
        Value::String(s) => Ok(s.clone()),
        _ => Err(ParseError::BlockPayloadExpectedString { op, key }),
    }
}

fn require_payload(
    value: Option<String>,
    op: &'static str,
    key: &'static str,
) -> Result<String, ParseError> {
    value.ok_or(ParseError::MissingBlockPayload { op, key })
}

pub fn parse_expect(value: &Value) -> Result<Expect, ParseError> {
    match value {
        Value::Number(n) => n
            .as_u64()
            .map(Expect::Exactly)
            .ok_or(ParseError::InvalidExpect),
        Value::Mapping(m) => {
            let mut min: Option<u64> = None;
            let mut max: Option<u64> = None;
            for (k, v) in m {
                match k.as_str() {
                    Some("min") => min = Some(expect_bound(v)?),
                    Some("max") => max = Some(expect_bound(v)?),
                    _ => return Err(ParseError::InvalidExpect),
                }
            }
            if min.is_none() && max.is_none() {
                return Err(ParseError::InvalidExpect);
            }
            if let (Some(a), Some(b)) = (min, max)
                && a > b
            {
                return Err(ParseError::InvalidExpect);
            }
            Ok(Expect::Range { min, max })
        }
        _ => Err(ParseError::InvalidExpect),
    }
}

fn expect_bound(value: &Value) -> Result<u64, ParseError> {
    value.as_u64().ok_or(ParseError::InvalidExpect)
}

fn walk_update_set(
    map: &Mapping,
    parent: &[String],
    out: &mut Vec<UpdateOperator>,
) -> Result<(), ParseError> {
    for (k, v) in map {
        let key_str = k.as_str().ok_or(ParseError::NonStringKey)?;
        let segments: Vec<String> = if key_str.contains('.') {
            let mut s = parent.to_vec();
            s.extend(key_str.split('.').map(|s| s.to_string()));
            s
        } else {
            let mut s = parent.to_vec();
            s.push(key_str.to_string());
            s
        };
        check_path_segments(&segments)?;
        out.push(UpdateOperator::Set {
            path: FieldPath(segments),
            value: v.clone(),
        });
    }
    Ok(())
}

fn walk_update_unset(
    map: &Mapping,
    parent: &[String],
    out: &mut Vec<UpdateOperator>,
) -> Result<(), ParseError> {
    for (k, _v) in map {
        let key_str = k.as_str().ok_or(ParseError::NonStringKey)?;
        let segments: Vec<String> = if key_str.contains('.') {
            let mut s = parent.to_vec();
            s.extend(key_str.split('.').map(|s| s.to_string()));
            s
        } else {
            let mut s = parent.to_vec();
            s.push(key_str.to_string());
            s
        };
        check_path_segments(&segments)?;
        out.push(UpdateOperator::Unset {
            path: FieldPath(segments),
        });
    }
    Ok(())
}

pub fn check_path_segments(segments: &[String]) -> Result<(), ParseError> {
    for seg in segments {
        if seg.is_empty() {
            return Err(ParseError::InvalidPathSegment {
                path: segments.to_vec(),
                reason: "empty segment",
            });
        }
        if is_operator_segment(seg) {
            return Err(ParseError::InvalidPathSegment {
                path: segments.to_vec(),
                reason: "segment starts with '$'",
            });
        }
        if seg.chars().any(|c| c.is_whitespace()) {
            return Err(ParseError::InvalidPathSegment {
                path: segments.to_vec(),
                reason: "segment contains whitespace",
            });
        }
        if seg.chars().any(|c| c.is_control()) {
            return Err(ParseError::InvalidPathSegment {
                path: segments.to_vec(),
                reason: "segment contains a control character",
            });
        }
    }
    Ok(())
}

fn parse_key_op(value: &Value, op: &'static str) -> Result<KeyOp, ParseError> {
    if let Some(s) = value.as_str() {
        return Ok(KeyOp::Eq(Key::from_stripped(s)));
    }
    if !value.is_mapping() {
        return Err(ParseError::GraphOpExpectedScalarOrMapping { op });
    }
    if let Some(mapping) = value.as_mapping() {
        let known = ["$eq", "$ne", "$in", "$nin", "$startsWith"];
        for (k, _) in mapping {
            if let Some(key_str) = k.as_str()
                && key_str.starts_with('$')
                && !known.contains(&key_str)
            {
                return Err(ParseError::UnknownOperator {
                    op: key_str.to_string(),
                    path: vec![op.to_string()],
                });
            }
        }
    }
    let m: RawKeyOpMap =
        serde_yaml::from_value(value.clone()).map_err(|_| ParseError::KeyOpForbidden { op })?;
    key_op_from_map(m, op)
}

fn key_op_from_map(m: RawKeyOpMap, op: &'static str) -> Result<KeyOp, ParseError> {
    let count = m.eq.is_some() as u8
        + m.ne.is_some() as u8
        + m.in_.is_some() as u8
        + m.nin.is_some() as u8
        + m.starts_with.is_some() as u8;
    if count != 1 {
        return Err(ParseError::KeyOpForbidden { op });
    }
    if let Some(s) = m.eq {
        return Ok(KeyOp::Eq(Key::from_stripped(&s)));
    }
    if let Some(s) = m.ne {
        return Ok(KeyOp::Ne(Key::from_stripped(&s)));
    }
    if let Some(list) = m.in_ {
        return Ok(KeyOp::In(string_list(list, op)?));
    }
    if let Some(list) = m.nin {
        return Ok(KeyOp::Nin(string_list(list, op)?));
    }
    if let Some(prefix) = m.starts_with {
        if prefix.is_empty() {
            return Err(ParseError::EmptyKeyPrefix);
        }
        return Ok(KeyOp::StartsWith(Key::name(&prefix)));
    }
    unreachable!()
}

fn string_list(list: Vec<Value>, op: &'static str) -> Result<Vec<Key>, ParseError> {
    if list.is_empty() {
        return Err(ParseError::EmptyOperatorList { op });
    }
    list.into_iter()
        .map(|v| {
            v.as_str()
                .map(Key::from_stripped)
                .ok_or(ParseError::OperatorExpectedString { op })
        })
        .collect()
}

fn pos_u32(i: i64, op: &'static str, modifier: &'static str) -> Result<u32, ParseError> {
    if i >= 1 {
        Ok(i as u32)
    } else {
        Err(ParseError::InvalidDepthValue { op, modifier })
    }
}

fn parse_max_bound(
    raw: Option<i64>,
    op: &'static str,
    modifier: &'static str,
) -> Result<u32, ParseError> {
    match raw {
        None => Ok(1),
        Some(0) => Ok(u32::MAX),
        Some(n) if n >= 1 => Ok((n as u64).min(u32::MAX as u64) as u32),
        Some(_) => Err(ParseError::InvalidDepthValue { op, modifier }),
    }
}

fn parse_min_bound(
    raw: Option<i64>,
    op: &'static str,
    modifier: &'static str,
) -> Result<u32, ParseError> {
    match raw {
        None => Ok(1),
        Some(n) => pos_u32(n, op, modifier),
    }
}

fn parse_relational_obj(value: &Value, op: &'static str) -> Result<RawRelationalObj, ParseError> {
    if matches!(value, Value::Sequence(_)) {
        return Err(ParseError::ArrayFormRemoved { op });
    }
    let mapping = value
        .as_mapping()
        .ok_or(ParseError::GraphOpExpectedScalarOrMapping { op })?;
    if mapping.is_empty() {
        return Err(ParseError::EmptyAnchorMapping { op });
    }
    serde_yaml::from_value(value.clone())
        .map_err(|_| ParseError::GraphOpExpectedScalarOrMapping { op })
}

fn match_to_filter(raw: &RawRelationalObj) -> Result<Filter, ParseError> {
    match raw.match_.as_ref() {
        Some(m) => build_filter_at(m.clone(), &[]),
        None => Ok(Filter::all()),
    }
}

fn parse_count_pred(value: &Value, op: &'static str) -> Result<CountPred, ParseError> {
    match value {
        Value::Number(_) => Ok(CountPred::eq(parse_count_int(value, op)?)),
        Value::Mapping(m) => {
            if m.is_empty() {
                return Err(ParseError::InvalidCountPredicate { op });
            }
            let mut comparisons = Vec::with_capacity(m.len());
            for (k, v) in m {
                let key = k.as_str().ok_or(ParseError::NonStringKey)?;
                let n = parse_count_int(v, op)?;
                let cmp = match key {
                    "$eq" => CountCmp::Eq(n),
                    "$ne" => CountCmp::Ne(n),
                    "$gt" => CountCmp::Gt(n),
                    "$gte" => CountCmp::Gte(n),
                    "$lt" => CountCmp::Lt(n),
                    "$lte" => CountCmp::Lte(n),
                    other => {
                        return Err(ParseError::UnknownOperator {
                            op: other.to_string(),
                            path: vec![op.to_string()],
                        });
                    }
                };
                comparisons.push(cmp);
            }
            Ok(CountPred::new(comparisons))
        }
        _ => Err(ParseError::InvalidCountPredicate { op }),
    }
}

fn parse_count_int(value: &Value, op: &'static str) -> Result<u64, ParseError> {
    match value {
        Value::Number(n) => {
            let i = n
                .as_i64()
                .ok_or(ParseError::OperatorExpectedInteger { op })?;
            if i < 0 {
                return Err(ParseError::OperatorExpectedNonNegativeInt { op });
            }
            Ok(i as u64)
        }
        _ => Err(ParseError::OperatorExpectedInteger { op }),
    }
}

fn parse_inclusion_arg(value: &Value, op: &'static str) -> Result<InclusionAnchor, ParseError> {
    if let Some(s) = value.as_str() {
        return Ok(InclusionAnchor::new(s, 1, 1));
    }
    let raw = parse_relational_obj(value, op)?;
    if raw.max_distance.is_some() {
        return Err(ParseError::WrongBoundFamily {
            op,
            modifier: "maxDistance",
        });
    }
    if raw.min_distance.is_some() {
        return Err(ParseError::WrongBoundFamily {
            op,
            modifier: "minDistance",
        });
    }
    let match_filter = match_to_filter(&raw)?;
    let max_depth = parse_max_bound(raw.max_depth, op, "maxDepth")?;
    let min_depth = parse_min_bound(raw.min_depth, op, "minDepth")?;
    if min_depth > max_depth {
        return Err(ParseError::DepthRangeInverted {
            op,
            sentinel: "maxDepth",
        });
    }
    let size = raw
        .size
        .as_ref()
        .map(|v| parse_count_pred(v, "$size"))
        .transpose()?;
    let mut anchor = InclusionAnchor::with_match(match_filter, min_depth, max_depth);
    anchor.size = size;
    Ok(anchor)
}

fn parse_reference_arg(value: &Value, op: &'static str) -> Result<ReferenceAnchor, ParseError> {
    if let Some(s) = value.as_str() {
        return Ok(ReferenceAnchor::new(s, 1, 1));
    }
    let raw = parse_relational_obj(value, op)?;
    if raw.max_depth.is_some() {
        return Err(ParseError::WrongBoundFamily {
            op,
            modifier: "maxDepth",
        });
    }
    if raw.min_depth.is_some() {
        return Err(ParseError::WrongBoundFamily {
            op,
            modifier: "minDepth",
        });
    }
    let match_filter = match_to_filter(&raw)?;
    let max_distance = parse_max_bound(raw.max_distance, op, "maxDistance")?;
    let min_distance = parse_min_bound(raw.min_distance, op, "minDistance")?;
    if min_distance > max_distance {
        return Err(ParseError::DepthRangeInverted {
            op,
            sentinel: "maxDistance",
        });
    }
    let size = raw
        .size
        .as_ref()
        .map(|v| parse_count_pred(v, "$size"))
        .transpose()?;
    let mut anchor = ReferenceAnchor::with_match(match_filter, min_distance, max_distance);
    anchor.size = size;
    Ok(anchor)
}

fn check_update_conflicts(ops: &[UpdateOperator]) -> Result<(), ParseError> {
    use std::collections::HashSet;
    let mut paths: HashSet<Vec<String>> = HashSet::new();
    let mut all_paths: Vec<Vec<String>> = Vec::new();
    for op in ops {
        let p = match op {
            UpdateOperator::Set { path, .. } | UpdateOperator::Unset { path } => &path.0,
        };
        if !paths.insert(p.clone()) {
            return Err(ParseError::SetUnsetConflict { path: p.clone() });
        }
        all_paths.push(p.clone());
    }

    for (i, a) in all_paths.iter().enumerate() {
        for (j, b) in all_paths.iter().enumerate() {
            if i == j {
                continue;
            }
            if is_prefix_of(a, b) {
                return Err(ParseError::SetUnsetConflict { path: b.clone() });
            }
        }
    }
    Ok(())
}

fn is_prefix_of(prefix: &[String], path: &[String]) -> bool {
    if prefix.len() >= path.len() {
        return false;
    }
    prefix.iter().zip(path.iter()).all(|(a, b)| a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str, kind: OperationKind) -> Result<Operation, ParseError> {
        parse_operation(yaml, kind)
    }

    fn parse_err(yaml: &str, kind: OperationKind) -> ParseError {
        parse(yaml, kind).expect_err("expected parse failure")
    }

    #[test]
    fn find_rejects_update_field() {
        let err = parse_err("update:\n  $set:\n    x: 1\n", OperationKind::Find);
        assert!(matches!(
            err,
            ParseError::OperationFieldNotAllowed {
                kind: OperationKind::Find,
                field: "update"
            }
        ));
    }

    #[test]
    fn find_parses_search() {
        let op = parse("search:\n  lexical: broken links\n", OperationKind::Find).unwrap();
        let Operation::Find(find) = op else {
            panic!("expected Find")
        };
        assert_eq!(
            find.search,
            Some(SearchSpec::new(Some("broken links".to_string()), None))
        );
    }

    #[test]
    fn find_parses_search_with_both_rankers() {
        let op = parse("search:\n  lexical: q1\n  fuzzy: q2\n", OperationKind::Find).unwrap();
        let Operation::Find(find) = op else {
            panic!("expected Find")
        };
        assert_eq!(
            find.search,
            Some(SearchSpec::new(
                Some("q1".to_string()),
                Some("q2".to_string())
            ))
        );
    }

    #[test]
    fn empty_search_rejected() {
        let err = parse_err("search: {}\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptySearch));
    }

    #[test]
    fn search_unknown_key_rejected() {
        let err = parse_err("search:\n  bogus: x\n", OperationKind::Find);
        assert!(matches!(err, ParseError::Wire(_)));
    }

    #[test]
    fn count_rejects_search() {
        let err = parse_err("search:\n  lexical: q\n", OperationKind::Count);
        assert!(matches!(
            err,
            ParseError::OperationFieldNotAllowed {
                kind: OperationKind::Count,
                field: "search"
            }
        ));
    }

    #[test]
    fn count_rejects_project_and_update() {
        let err = parse_err("project:\n  x: 1\n", OperationKind::Count);
        assert!(matches!(
            err,
            ParseError::OperationFieldNotAllowed {
                kind: OperationKind::Count,
                field: "project"
            }
        ));
    }

    #[test]
    fn update_requires_filter() {
        let err = parse_err("update:\n  $set:\n    x: 1\n", OperationKind::Update);
        assert!(matches!(
            err,
            ParseError::MissingRequiredField {
                kind: OperationKind::Update,
                field: "filter"
            }
        ));
    }

    #[test]
    fn update_requires_update_field() {
        let err = parse_err("filter:\n  status: draft\n", OperationKind::Update);
        assert!(matches!(
            err,
            ParseError::MissingRequiredField {
                kind: OperationKind::Update,
                field: "update"
            }
        ));
    }

    #[test]
    fn delete_requires_filter() {
        let err = parse_err("limit: 10\n", OperationKind::Delete);
        assert!(matches!(
            err,
            ParseError::MissingRequiredField {
                kind: OperationKind::Delete,
                field: "filter"
            }
        ));
    }

    #[test]
    fn delete_with_empty_filter_ok() {
        let op = parse("filter: {}\n", OperationKind::Delete).unwrap();
        assert!(matches!(op, Operation::Delete(_)));
    }

    #[test]
    fn scope_field_rejected_at_wire() {
        let err = parse_err("scope:\n  notes/foo: { self: true }\n", OperationKind::Find);
        assert!(matches!(err, ParseError::Wire(_)));
    }

    #[test]
    fn filter_mixed_dollar_and_bare_rejected() {
        let err = parse_err(
            "filter:\n  author:\n    $eq: dmytro\n    name: dmytro\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::MixedDollarAndBare { .. }));
    }

    #[test]
    fn filter_top_level_bare_and_dollar_implicit_and() {
        let op = parse(
            "filter:\n  type: tracker\n  $or:\n    - status: open\n    - status: pending\n",
            OperationKind::Find,
        )
        .unwrap();
        let Operation::Find(find) = op else {
            panic!("expected Find")
        };
        let parts = match find.filter.unwrap() {
            Filter::And(p) => p,
            other => panic!("expected And, got {:?}", other),
        };
        assert_eq!(parts.len(), 2);
        match &parts[0] {
            Filter::Or(branches) => assert_eq!(branches.len(), 2),
            other => panic!("expected Or first (dollar group), got {:?}", other),
        }
        match &parts[1] {
            Filter::Field { path, op: _ } => {
                assert_eq!(path.segments(), &["type".to_string()]);
            }
            other => panic!("expected Field second (bare group), got {:?}", other),
        }
    }

    #[test]
    fn filter_top_level_not_rejected() {
        let err = parse_err("filter:\n  $not:\n    status: draft\n", OperationKind::Find);
        assert!(matches!(err, ParseError::TopLevelNotNotSupported { .. }));
    }

    #[test]
    fn filter_empty_and_rejected() {
        let err = parse_err("filter:\n  $and: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$and" }));
    }

    #[test]
    fn filter_empty_or_rejected() {
        let err = parse_err("filter:\n  $or: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$or" }));
    }

    #[test]
    fn filter_empty_in_rejected() {
        let err = parse_err("filter:\n  status:\n    $in: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$in" }));
    }

    #[test]
    fn filter_empty_nin_rejected() {
        let err = parse_err("filter:\n  status:\n    $nin: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$nin" }));
    }

    #[test]
    fn filter_empty_type_rejected() {
        let err = parse_err("filter:\n  x:\n    $type: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$type" }));
    }

    #[test]
    fn filter_empty_all_rejected() {
        let err = parse_err("filter:\n  tags:\n    $all: []\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptyOperatorList { op: "$all" }));
    }

    #[test]
    fn filter_dotted_key_resolves_to_segments() {
        let op = parse("filter:\n  author.name: dmytro\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let f = find.filter.unwrap();
            if let Filter::Field { path, .. } = f {
                assert_eq!(path.0, vec!["author".to_string(), "name".to_string()]);
            } else {
                panic!("expected Field, got {:?}", f);
            }
        } else {
            panic!()
        }
    }

    #[test]
    fn project_accepts_one_true_null() {
        let op = parse("project:\n  a: 1\n  b: true\n  c: ~\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let p = find.project;
            assert_eq!(p.fields.len(), 3);
            assert_eq!(p.fields[0].output, "a");
        } else {
            panic!()
        }
    }

    #[test]
    fn project_rejects_zero() {
        let err = parse_err("project:\n  a: 0\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidProjectionValue { .. }));
    }

    #[test]
    fn project_rejects_false() {
        let err = parse_err("project:\n  a: false\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidProjectionValue { .. }));
    }

    #[test]
    fn project_string_source_resolves_to_path() {
        let op = parse("project:\n  name: author.name\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let p = find.project;
            assert_eq!(p.fields[0].output, "name");
            match &p.fields[0].source {
                ProjectionSource::Frontmatter(fp) => {
                    assert_eq!(fp.0, vec!["author".to_string(), "name".to_string()]);
                }
                _ => panic!("expected frontmatter source"),
            }
        } else {
            panic!()
        }
    }

    #[test]
    fn project_pseudo_source_resolves() {
        let op = parse(
            "project:\n  body: $content\n  parents: $includedBy\n",
            OperationKind::Find,
        )
        .unwrap();
        if let Operation::Find(find) = op {
            let p = find.project;
            assert_eq!(p.fields.len(), 2);
            assert_eq!(p.fields[0].output, "body");
            assert!(matches!(
                p.fields[0].source,
                ProjectionSource::Pseudo(PseudoField::Content)
            ));
            assert!(matches!(
                p.fields[1].source,
                ProjectionSource::Pseudo(PseudoField::IncludedBy)
            ));
        } else {
            panic!()
        }
    }

    #[test]
    fn project_unknown_pseudo_rejected() {
        let err = parse_err("project:\n  x: $bogus\n", OperationKind::Find);
        assert!(matches!(err, ParseError::UnknownProjectionSource { .. }));
    }

    #[test]
    fn project_top_level_predicate_lowers_to_content() {
        let op = parse("project:\n  $header: {}\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let p = find.project;
            assert_eq!(p.base, ProjectionBase::Empty);
            assert_eq!(p.fields.len(), 2);
            assert_eq!(p.fields[0].output, "key");
            assert!(matches!(
                p.fields[0].source,
                ProjectionSource::Pseudo(PseudoField::Key)
            ));
            assert_eq!(p.fields[1].output, "content");
            assert!(matches!(
                p.fields[1].source,
                ProjectionSource::ContentBlocks(_)
            ));
        } else {
            panic!()
        }
    }

    #[test]
    fn project_top_level_unknown_operator_rejected() {
        let err = parse_err("project:\n  $x: 1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::UnknownBlockOperator { .. }));
    }

    #[test]
    fn project_top_level_mixed_keys_rejected() {
        let err = parse_err(
            "project:\n  key: $key\n  $header: {}\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::BareKeyInBlockPredicate { .. }));
    }

    #[test]
    fn add_fields_reserved_output_rejected() {
        let err = parse_err("addFields:\n  $header: {}\n", OperationKind::Find);
        assert!(matches!(err, ParseError::ReservedOutputName { .. }));
    }

    #[test]
    fn project_dotted_output_rejected() {
        let err = parse_err("project:\n  author.name: 1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::NestedProjectionOutput { .. }));
    }

    #[test]
    fn project_and_add_fields_conflict() {
        let err = parse_err(
            "project:\n  title: 1\naddFields:\n  status: 1\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::ProjectAddFieldsConflict));
    }

    #[test]
    fn add_fields_extend_mode() {
        let op = parse("addFields:\n  body: $content\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let p = find.project;
            assert_eq!(p.base, ProjectionBase::Document);
            assert_eq!(p.fields.len(), 1);
            assert_eq!(p.fields[0].output, "body");
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_accepts_one_ascending() {
        let op = parse("sort:\n  a: 1\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.key.0, vec!["a".to_string()]);
            assert_eq!(s.dir, SortDir::Asc);
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_accepts_minus_one_descending() {
        let op = parse("sort:\n  modified_at: -1\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.key.0, vec!["modified_at".to_string()]);
            assert_eq!(s.dir, SortDir::Desc);
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_dotted_key_resolves() {
        let op = parse("sort:\n  author.name: 1\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.key.0, vec!["author".to_string(), "name".to_string()]);
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_accepts_order_mapping_without_collation() {
        let op = parse("sort:\n  a: { order: -1 }\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.dir, SortDir::Desc);
            assert_eq!(s.collation, None);
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_accepts_binary_collation() {
        let op = parse(
            "sort:\n  a: { order: 1, collation: binary }\n",
            OperationKind::Find,
        )
        .unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.dir, SortDir::Asc);
            assert_eq!(s.collation, Some(Collation::Binary));
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_accepts_locale_collation() {
        let op = parse(
            "sort:\n  a: { order: 1, collation: sv-SE }\n",
            OperationKind::Find,
        )
        .unwrap();
        if let Operation::Find(find) = op {
            let s = find.sort.unwrap();
            assert_eq!(s.collation, Some(Collation::Locale("sv-SE".to_string())));
        } else {
            panic!()
        }
    }

    #[test]
    fn sort_mapping_requires_order() {
        let err = parse_err("sort:\n  a: { collation: binary }\n", OperationKind::Find);
        assert!(matches!(err, ParseError::SortMissingOrder { .. }));
        assert_eq!(
            err.to_string(),
            "sort for 'a' must set 'order' to 1 (asc) or -1 (desc)"
        );
    }

    #[test]
    fn sort_mapping_rejects_unknown_option() {
        let err = parse_err(
            "sort:\n  a: { order: 1, direction: 1 }\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::UnknownSortOption { .. }));
    }

    #[test]
    fn sort_mapping_rejects_unknown_collation() {
        let err = parse_err(
            "sort:\n  a: { order: 1, collation: natural }\n",
            OperationKind::Find,
        );
        assert_eq!(
            err.to_string(),
            "sort collation for 'a' must be 'binary' or a locale tag such as 'sv-SE', got 'natural'"
        );
    }

    #[test]
    fn sort_mapping_reports_non_string_collation() {
        let err = parse_err(
            "sort:\n  a: { order: 1, collation: 1 }\n",
            OperationKind::Find,
        );
        assert_eq!(
            err.to_string(),
            "sort collation for 'a' must be 'binary' or a locale tag such as 'sv-SE', got '1'"
        );
        let err = parse_err(
            "sort:\n  a: { order: 1, collation: null }\n",
            OperationKind::Find,
        );
        assert_eq!(
            err.to_string(),
            "sort collation for 'a' must be 'binary' or a locale tag such as 'sv-SE', got 'null'"
        );
    }

    #[test]
    fn sort_mapping_rejects_posix_style_locale() {
        let err = parse_err(
            "sort:\n  a: { order: 1, collation: sv_SE }\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::InvalidCollation { .. }));
    }

    #[test]
    fn sort_mapping_rejects_bad_order() {
        let err = parse_err("sort:\n  a: { order: 0 }\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidSortValue { .. }));
    }

    #[test]
    fn sort_rejects_zero() {
        let err = parse_err("sort:\n  a: 0\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidSortValue { .. }));
    }

    #[test]
    fn sort_rejects_multi_key() {
        let err = parse_err("sort:\n  a: 1\n  b: -1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::MultiKeySortNotSupportedV1));
    }

    #[test]
    fn sort_empty_rejected() {
        let err = parse_err("sort: {}\n", OperationKind::Find);
        assert!(matches!(err, ParseError::EmptySort));
    }

    #[test]
    fn limit_negative_rejected() {
        let err = parse_err("limit: -1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::NegativeLimit(-1)));
    }

    #[test]
    fn limit_zero_accepted() {
        let op = parse("limit: 0\n", OperationKind::Find).unwrap();
        if let Operation::Find(find) = op {
            let l = find.limit.unwrap();
            assert!(l.is_unbounded());
        } else {
            panic!()
        }
    }

    #[test]
    fn update_empty_rejected() {
        let err = parse_err("filter: {}\nupdate: {}\n", OperationKind::Update);
        assert!(matches!(err, ParseError::EmptyUpdate));
    }

    #[test]
    fn update_empty_set_rejected() {
        let err = parse_err("filter: {}\nupdate:\n  $set: {}\n", OperationKind::Update);
        assert!(matches!(
            err,
            ParseError::EmptyUpdateOperator { op: "$set" }
        ));
    }

    #[test]
    fn update_underscore_field_accepted() {
        let parsed = parse(
            "filter: {}\nupdate:\n  $set:\n    _x: 1\n",
            OperationKind::Update,
        )
        .expect("an underscore field is an ordinary field");
        let Operation::Update(op) = parsed else {
            panic!("expected an update operation");
        };
        assert_eq!(
            op.update.operators,
            vec![UpdateOperator::Set {
                path: FieldPath(vec!["_x".to_string()]),
                value: Value::Number(1.into()),
            }]
        );
    }

    #[test]
    fn update_at_field_accepted() {
        let parsed = parse(
            "filter: {}\nupdate:\n  $set:\n    \"@user\": foo\n",
            OperationKind::Update,
        )
        .expect("an at-sign field is an ordinary field");
        let Operation::Update(op) = parsed else {
            panic!("expected an update operation");
        };
        assert_eq!(
            op.update.operators,
            vec![UpdateOperator::Set {
                path: FieldPath(vec!["@user".to_string()]),
                value: Value::String("foo".to_string()),
            }]
        );
    }

    #[test]
    fn update_hash_field_accepted() {
        let parsed = parse(
            "filter: {}\nupdate:\n  $set:\n    \"#tag\": 1\n",
            OperationKind::Update,
        )
        .expect("a hash field is an ordinary field");
        let Operation::Update(op) = parsed else {
            panic!("expected an update operation");
        };
        assert_eq!(
            op.update.operators,
            vec![UpdateOperator::Set {
                path: FieldPath(vec!["#tag".to_string()]),
                value: Value::Number(1.into()),
            }]
        );
    }

    #[test]
    fn update_dollar_field_rejected() {
        let err = parse_err(
            "filter: {}\nupdate:\n  $set:\n    a.$b: 1\n",
            OperationKind::Update,
        );
        assert_eq!(
            err.to_string(),
            "invalid path segment in 'a.$b': segment starts with '$'"
        );
    }

    #[test]
    fn update_unset_dollar_field_rejected() {
        let err = parse_err(
            "filter: {}\nupdate:\n  $unset:\n    a.$b: true\n",
            OperationKind::Update,
        );
        assert_eq!(
            err.to_string(),
            "invalid path segment in 'a.$b': segment starts with '$'"
        );
    }

    #[test]
    fn filter_dollar_segment_rejected() {
        let err = parse_err("filter:\n  a.$b: 1\n", OperationKind::Find);
        assert_eq!(
            err.to_string(),
            "invalid path segment in 'a.$b': segment starts with '$'"
        );
    }

    #[test]
    fn sort_dollar_segment_rejected() {
        let err = parse_err("filter: {}\nsort:\n  a.$b: 1\n", OperationKind::Find);
        assert_eq!(
            err.to_string(),
            "invalid path segment in 'a.$b': segment starts with '$'"
        );
    }

    #[test]
    fn projection_dollar_segment_source_rejected() {
        let err = parse_err("filter: {}\nproject:\n  x: a.$b\n", OperationKind::Find);
        assert_eq!(
            err.to_string(),
            "invalid path segment in 'a.$b': segment starts with '$'"
        );
    }

    #[test]
    fn projection_underscore_output_accepted() {
        let parsed = parse("filter: {}\nproject:\n  _private: 1\n", OperationKind::Find)
            .expect("an underscore output name is ordinary");
        let Operation::Find(op) = parsed else {
            panic!("expected a find operation");
        };
        assert_eq!(
            op.project.fields,
            vec![ProjectionField {
                output: "_private".to_string(),
                source: ProjectionSource::Frontmatter(FieldPath(vec!["_private".to_string()])),
            }]
        );
    }

    #[test]
    fn update_dollar_prefix_inside_a_value_is_data() {
        let parsed = parse(
            "filter: {}\nupdate:\n  $set:\n    selector:\n      type: { $in: [note, decision] }\n",
            OperationKind::Update,
        )
        .expect("a $ prefix inside a value is data, not a field");
        let Operation::Update(op) = parsed else {
            panic!("expected an update operation");
        };
        assert_eq!(op.update.operators.len(), 1);
        assert!(matches!(
            &op.update.operators[0],
            UpdateOperator::Set { path, .. } if path.0 == vec!["selector".to_string()]
        ));
    }

    #[test]
    fn update_set_unset_same_path_rejected() {
        let err = parse_err(
            "filter: {}\nupdate:\n  $set:\n    a: 1\n  $unset:\n    a: \"\"\n",
            OperationKind::Update,
        );
        assert!(matches!(err, ParseError::SetUnsetConflict { .. }));
    }

    #[test]
    fn update_set_prefix_unset_rejected() {
        let err = parse_err(
            "filter: {}\nupdate:\n  $set:\n    a: 1\n  $unset:\n    \"a.b\": \"\"\n",
            OperationKind::Update,
        );
        assert!(matches!(err, ParseError::SetUnsetConflict { .. }));
    }

    #[test]
    fn type_bare_yaml_null_is_rejected_with_specific_error() {
        let err = parse_err("filter:\n  field:\n    $type: null\n", OperationKind::Find);
        assert!(matches!(err, ParseError::TypeBareYamlNull));
    }

    #[test]
    fn type_bare_yaml_null_in_list_is_rejected_with_specific_error() {
        let err = parse_err(
            "filter:\n  field:\n    $type: [string, null]\n",
            OperationKind::Find,
        );
        assert!(matches!(err, ParseError::TypeBareYamlNull));
    }

    #[test]
    fn type_quoted_null_string_is_accepted() {
        let op = parse(
            "filter:\n  field:\n    $type: \"null\"\n",
            OperationKind::Find,
        );
        assert!(op.is_ok(), "got: {:?}", op.err());
    }

    #[test]
    fn explicit_and_with_single_child_is_preserved() {
        let op = parse(
            "filter:\n  $and:\n    - status: draft\n",
            OperationKind::Find,
        )
        .unwrap();
        if let Operation::Find(find) = op {
            match find.filter.unwrap() {
                Filter::And(children) => assert_eq!(children.len(), 1),
                other => panic!("expected And wrapper, got {:?}", other),
            }
        } else {
            panic!()
        }
    }

    #[test]
    fn explicit_or_with_single_child_is_preserved() {
        let op = parse(
            "filter:\n  $or:\n    - status: draft\n",
            OperationKind::Find,
        )
        .unwrap();
        if let Operation::Find(find) = op {
            match find.filter.unwrap() {
                Filter::Or(children) => assert_eq!(children.len(), 1),
                other => panic!("expected Or wrapper, got {:?}", other),
            }
        } else {
            panic!()
        }
    }

    #[test]
    fn size_float_distinguishes_from_negative() {
        let float_err = parse_err("filter:\n  tags:\n    $size: 1.5\n", OperationKind::Find);
        assert!(matches!(
            float_err,
            ParseError::OperatorExpectedInteger { op: "$size" }
        ));
        let neg_err = parse_err("filter:\n  tags:\n    $size: -1\n", OperationKind::Find);
        assert!(matches!(
            neg_err,
            ParseError::OperatorExpectedNonNegativeInt { op: "$size" }
        ));
    }

    #[test]
    fn filter_path_with_whitespace_rejected() {
        let err = parse_err("filter:\n  \"foo .bar\": 1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidPathSegment { .. }));
    }

    #[test]
    fn projection_path_with_whitespace_rejected() {
        let err = parse_err("project:\n  \" foo\": 1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidPathSegment { .. }));
    }

    #[test]
    fn sort_path_with_empty_segment_rejected() {
        let err = parse_err("sort:\n  \"a..b\": 1\n", OperationKind::Find);
        assert!(matches!(err, ParseError::InvalidPathSegment { .. }));
    }

    #[test]
    fn update_set_path_with_control_char_rejected() {
        let err = parse_err(
            "filter: {}\nupdate:\n  $set:\n    \"foo\\tbar\": 1\n",
            OperationKind::Update,
        );
        assert!(matches!(err, ParseError::InvalidPathSegment { .. }));
    }

    #[test]
    fn update_set_dotted_path_resolves() {
        let op = parse(
            "filter: {}\nupdate:\n  $set:\n    \"a.b.c\": 1\n",
            OperationKind::Update,
        )
        .unwrap();
        if let Operation::Update(u) = op {
            assert_eq!(u.update.operators.len(), 1);
            if let UpdateOperator::Set { path, .. } = &u.update.operators[0] {
                assert_eq!(path.0, vec!["a", "b", "c"]);
            } else {
                panic!()
            }
        } else {
            panic!()
        }
    }
}
