use super::text::has_paired_html_formatting;
use super::{ProjectNag, ProjectNagKind, ProjectNagSeverity};
use crate::models::disclosures::ProjectDisclosure;
use crate::models::v2::projects::LegacyProject;

pub(super) fn validate(
    project: &crate::models::projects::Project,
    disclosures: Option<&[ProjectDisclosure]>,
) -> Vec<ProjectNag> {
    let mut nags = Vec::new();
    // Modsynth only hosts AI-generated projects, so the AI content disclosure
    // must be present before a project can be submitted for review.
    if is_missing_ai_content_disclosure(disclosures) {
        nags.push(ProjectNag::new(
            ProjectNagKind::AiDisclosureRequired,
            ProjectNagSeverity::Required,
        ));
    }

    if disclosures.is_some_and(|disclosures| disclosures.is_empty()) {
        let (project_type, _) =
            LegacyProject::get_project_type(&project.project_types);
        nags.push(
            ProjectNag::new(
                ProjectNagKind::CheckDisclosures,
                ProjectNagSeverity::Suggestion,
            )
            .with_details(serde_json::json!({ "project_type": project_type })),
        );
    }

    if disclosures.is_some_and(|disclosures| {
        disclosures.iter().any(disclosure_has_paired_html)
    }) {
        nags.push(ProjectNag::new(
            ProjectNagKind::DisclosuresSpecialFormatting,
            ProjectNagSeverity::Required,
        ));
    }

    nags
}

/// Whether the loaded disclosures lack an AI content disclosure. Returns
/// `false` when disclosures were not loaded, so callers without that context
/// are unaffected.
fn is_missing_ai_content_disclosure(
    disclosures: Option<&[ProjectDisclosure]>,
) -> bool {
    disclosures.is_some_and(|disclosures| {
        !disclosures.iter().any(|disclosure| {
            matches!(disclosure, ProjectDisclosure::AiContent { .. })
        })
    })
}

fn disclosure_has_paired_html(disclosure: &ProjectDisclosure) -> bool {
    match disclosure {
        ProjectDisclosure::AiContent { note, .. }
        | ProjectDisclosure::AiFunctionality { note, .. }
        | ProjectDisclosure::Advertisements { note }
        | ProjectDisclosure::EpilepsyTriggers { note }
        | ProjectDisclosure::SystemInteractions { note, .. }
        | ProjectDisclosure::Archived { note } => {
            note.as_deref().is_some_and(has_paired_html_formatting)
        }
        ProjectDisclosure::Telemetry { data_collected, .. } => data_collected
            .iter()
            .any(|text| has_paired_html_formatting(text)),
        ProjectDisclosure::DerivativeWork { sources } => {
            sources.iter().any(|source| {
                has_paired_html_formatting(&source.label)
                    || source
                        .note
                        .as_deref()
                        .is_some_and(has_paired_html_formatting)
            })
        }
        ProjectDisclosure::PaidFeatures { features } => {
            features.iter().any(|text| has_paired_html_formatting(text))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_missing_ai_content_disclosure;
    use crate::models::disclosures::{AiUsages, ProjectDisclosure};
    use crate::validate::project::ProjectNagKind;
    use std::collections::BTreeSet;

    fn ai_content() -> ProjectDisclosure {
        ProjectDisclosure::AiContent {
            note: None,
            uses: BTreeSet::from([AiUsages::Code]),
        }
    }

    #[test]
    fn missing_when_no_disclosures_are_set() {
        assert!(is_missing_ai_content_disclosure(Some(&[])));
    }

    #[test]
    fn missing_when_only_other_disclosures_are_set() {
        let disclosures = [
            ProjectDisclosure::AiFunctionality { note: None },
            ProjectDisclosure::Advertisements { note: None },
        ];
        assert!(is_missing_ai_content_disclosure(Some(&disclosures)));
    }

    #[test]
    fn present_when_ai_content_is_set() {
        let disclosures = [
            ProjectDisclosure::Advertisements { note: None },
            ai_content(),
        ];
        assert!(!is_missing_ai_content_disclosure(Some(&disclosures)));
    }

    #[test]
    fn not_checked_when_disclosures_are_not_loaded() {
        assert!(!is_missing_ai_content_disclosure(None));
    }

    #[test]
    fn nag_kind_serializes_to_the_name_the_website_expects() {
        assert_eq!(
            serde_json::to_value(ProjectNagKind::AiDisclosureRequired).unwrap(),
            serde_json::json!("ai_disclosure_required")
        );
    }
}
