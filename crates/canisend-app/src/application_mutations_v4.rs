use std::path::{Path, PathBuf};

use canisend_contracts::{
    ActorKind, ApplicationId, EntityId, PrivacyClassification, Sha256Digest, WorkspaceSourceKindV4,
};
use canisend_io::EmbeddedTypstCompiler;
use canisend_store::{
    ApplicationAssociationServiceV4, ApplicationDeliverableReviseRequestV4,
    ApplicationFlowApproveRequestV3, ApplicationFlowComposeRequestV3,
    ApplicationFlowExportReadModelV3, ApplicationFlowReviewReadModelV3, ApplicationFlowServiceV3,
    ApplicationModelCommitResultV3, ApplicationMutationServiceV4, ApplicationPlanConfirmRequestV4,
    ApplicationPlanProposeRequestV4, ApplicationRequirementConfirmRequestV4,
    ApplicationRequirementExtractRequestV4, ApplicationRequirementReviseRequestV4,
    ApplicationSourceReviseRequestV4, LocalTaskDraftRequestV4, LocalTaskServiceV4,
    StoredApplicationModelV3,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    ActionReceipt, Application, ApplicationError, ApprovalBinding, ApprovalBroker,
    ApprovalBrokerError, ApprovalDisposition, ApprovalKind, ApprovalScope, ApprovalSourceVersion,
    PrivateExportConsent, PrivateReadConsent, application::open_workspace_v4,
    application_flow_v3::ApplicationFlowExportRequestV3,
    approval_disposition_for_application_error, workflow_pack::resolve_exact_pack,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationMutationPreviewV4<T> {
    pub context: crate::ApplicationResourceContextV4,
    pub request: T,
    pub preview_sha256: Sha256Digest,
    pub changes: Vec<String>,
    pub submission_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationMutationApprovalPreviewV4<T> {
    pub preview_token: String,
    pub expires_at_unix_ms: u64,
    pub remaining_ttl_seconds: u64,
    pub preview: ActionReceipt<ApplicationMutationPreviewV4<T>>,
}

/// An unchanged request is a read result and carries no approval token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ApplicationRequirementRevisionPreviewV4 {
    Approval(ApplicationMutationApprovalPreviewV4<ApplicationRequirementReviseRequestV4>),
    Unchanged {
        preview: ActionReceipt<ApplicationMutationPreviewV4<ApplicationRequirementReviseRequestV4>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ApplicationSourceRevisionPreviewV4 {
    Approval(ApplicationMutationApprovalPreviewV4<ApplicationSourceReviseRequestV4>),
    Unchanged {
        preview: ActionReceipt<ApplicationMutationPreviewV4<ApplicationSourceReviseRequestV4>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
enum PendingApplicationMutationV4 {
    SourceRevise {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationSourceReviseRequestV4>,
    },
    RequirementRevise {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationRequirementReviseRequestV4>,
    },
    RequirementExtract {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationRequirementExtractRequestV4>,
    },
    RequirementConfirm {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationRequirementConfirmRequestV4>,
    },
    PlanPropose {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationPlanProposeRequestV4>,
    },
    PlanConfirm {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationPlanConfirmRequestV4>,
    },
    DeliverableDraft {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationFlowComposeRequestV3>,
    },
    LocalTaskDraft {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<LocalTaskDraftRequestV4>,
    },
    DeliverableRevise {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationDeliverableReviseRequestV4>,
    },
    ReviewDisposition {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationFlowApproveRequestV3>,
    },
    ExportPrepare {
        workspace: PathBuf,
        preview: ApplicationMutationPreviewV4<ApplicationFlowExportRequestV3>,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum ApplicationMutationApprovalErrorV4 {
    #[error("{0}")]
    Application(#[from] ApplicationError),
    #[error("{0}")]
    Approval(#[from] ApprovalBrokerError),
    #[error("the Application mutation approval was explicitly denied")]
    Denied,
    #[error("the Application mutation approval does not match the reviewed operation or preview")]
    BindingMismatch,
}

#[derive(Debug, Clone, Default)]
pub struct ApplicationMutationApprovalBrokerV4 {
    broker: ApprovalBroker<PendingApplicationMutationV4>,
}

impl ApplicationMutationApprovalBrokerV4 {
    /// Return the Broker-owned preview, never caller-supplied display text or a new grant.
    pub fn confirmation_preview(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        token: &str,
        digest: &Sha256Digest,
        kind: ApprovalKind,
    ) -> Result<impl Serialize, ApplicationMutationApprovalErrorV4> {
        let current = Application::application_model_v4(root, application_id.as_str())?.data;
        let context = resource_context(&current);
        let binding = ApprovalBinding::new(
            kind,
            mutation_scope(root, application_id, &context)?,
            Some(application_id.to_string()),
            ApprovalSourceVersion::RevisionAndSnapshot {
                revision: context.application_revision,
                snapshot_sha256: digest.clone(),
            },
        );
        Ok(self.broker.review(token, &binding)?)
    }

    pub fn preview_requirement_extraction(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementExtractRequestV4,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationRequirementExtractRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt =
            Application::preview_requirement_extraction_v4(root, application_id, request, consent)?;
        self.insert(
            root,
            ApprovalKind::ApplicationRequirementExtraction,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::RequirementExtract {
                workspace,
                preview,
            },
        )
    }

    pub fn preview_source_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationSourceReviseRequestV4,
    ) -> Result<ApplicationSourceRevisionPreviewV4, ApplicationMutationApprovalErrorV4> {
        let receipt = Application::preview_source_revision_v4(root, application_id, request)?;
        if receipt.data.changes.is_empty() {
            return Ok(ApplicationSourceRevisionPreviewV4::Unchanged { preview: receipt });
        }
        self.insert(
            root,
            ApprovalKind::ApplicationSourceRevision,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::SourceRevise { workspace, preview },
        )
        .map(ApplicationSourceRevisionPreviewV4::Approval)
    }

    pub fn preview_requirement_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementReviseRequestV4,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ApplicationRequirementRevisionPreviewV4, ApplicationMutationApprovalErrorV4> {
        let receipt =
            Application::preview_requirement_revision_v4(root, application_id, request, consent)?;
        if receipt.data.changes.is_empty() {
            return Ok(ApplicationRequirementRevisionPreviewV4::Unchanged { preview: receipt });
        }
        self.insert(
            root,
            ApprovalKind::ApplicationRequirementRevision,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::RequirementRevise {
                workspace,
                preview,
            },
        )
        .map(ApplicationRequirementRevisionPreviewV4::Approval)
    }

    pub fn preview_requirement_confirmation(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementConfirmRequestV4,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationRequirementConfirmRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt =
            Application::preview_requirement_confirmation_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::ApplicationRequirementConfirmation,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::RequirementConfirm {
                workspace,
                preview,
            },
        )
    }

    pub fn preview_plan_proposal(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanProposeRequestV4,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationPlanProposeRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt = Application::preview_plan_proposal_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::ApplicationPlanProposal,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::PlanPropose { workspace, preview },
        )
    }

    pub fn preview_plan_confirmation(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanConfirmRequestV4,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationPlanConfirmRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt = Application::preview_plan_confirmation_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::ApplicationPlanConfirmation,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::PlanConfirm { workspace, preview },
        )
    }

    pub fn preview_deliverable_draft(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowComposeRequestV3,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationFlowComposeRequestV3>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt = Application::preview_deliverable_draft_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::DeliverableDraft,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::DeliverableDraft {
                workspace,
                preview,
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn preview_local_task_draft(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        task_id: &EntityId,
        expected_generation: u64,
        candidate_sha256: &Sha256Digest,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<LocalTaskDraftRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        if consent.is_none() {
            return Err(private_read_required(
                "Reading a local task candidate requires explicit private-read consent",
            )
            .into());
        }
        let request = {
            let mut workspace = open_workspace_v4(root)?;
            let service = LocalTaskServiceV4::new(&mut workspace.database, &workspace.blobs);
            if service
                .show(task_id)
                .map_err(ApplicationError::from)?
                .application
                .id
                != *application_id
            {
                return Err(ApplicationMutationApprovalErrorV4::BindingMismatch);
            }
            service
                .draft_request(task_id, expected_generation, candidate_sha256)
                .map_err(ApplicationError::from)?
        };
        let receipt = Application::preview_local_task_draft_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::DeliverableDraft,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::LocalTaskDraft {
                workspace,
                preview,
            },
        )
    }

    pub fn preview_deliverable_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationDeliverableReviseRequestV4,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationDeliverableReviseRequestV4>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt = Application::preview_deliverable_revision_v4(root, application_id, request)?;
        self.insert(
            root,
            ApprovalKind::DeliverableRevision,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::DeliverableRevise {
                workspace,
                preview,
            },
        )
    }

    pub fn preview_review_disposition(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowApproveRequestV3,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationFlowApproveRequestV3>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt =
            Application::preview_review_disposition_v4(root, application_id, request, consent)?;
        self.insert(
            root,
            ApprovalKind::ReviewDisposition,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::ReviewDisposition {
                workspace,
                preview,
            },
        )
    }

    pub fn preview_export_prepare(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowExportRequestV3,
        consent: Option<PrivateExportConsent>,
    ) -> Result<
        ApplicationMutationApprovalPreviewV4<ApplicationFlowExportRequestV3>,
        ApplicationMutationApprovalErrorV4,
    > {
        let receipt =
            Application::preview_export_prepare_v4(root, application_id, request, consent)?;
        self.insert(
            root,
            ApprovalKind::ExportPrepare,
            application_id,
            receipt,
            |workspace, preview| PendingApplicationMutationV4::ExportPrepare { workspace, preview },
        )
    }

    pub fn commit_requirement_confirmation(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationRequirementConfirmation,
            |pending| match pending {
                PendingApplicationMutationV4::RequirementConfirm { workspace, preview } => {
                    Ok(Application::commit_requirement_confirmation_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_requirement_extraction(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationRequirementExtraction,
            |pending| match pending {
                PendingApplicationMutationV4::RequirementExtract { workspace, preview } => {
                    Ok(Application::commit_requirement_extraction_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                        consent,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_source_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationSourceRevision,
            |pending| match pending {
                PendingApplicationMutationV4::SourceRevise { workspace, preview } => {
                    Ok(Application::commit_source_revision_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_requirement_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationRequirementRevision,
            |pending| match pending {
                PendingApplicationMutationV4::RequirementRevise { workspace, preview } => {
                    Ok(Application::commit_requirement_revision_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                        consent,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_plan_proposal(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationPlanProposal,
            |pending| match pending {
                PendingApplicationMutationV4::PlanPropose { workspace, preview } => {
                    Ok(Application::commit_plan_proposal_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_plan_confirmation(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ApplicationPlanConfirmation,
            |pending| match pending {
                PendingApplicationMutationV4::PlanConfirm { workspace, preview } => {
                    Ok(Application::commit_plan_confirmation_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_deliverable_draft(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::DeliverableDraft,
            |pending| match pending {
                PendingApplicationMutationV4::DeliverableDraft { workspace, preview } => {
                    Ok(Application::commit_deliverable_draft_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                PendingApplicationMutationV4::LocalTaskDraft { workspace, preview } => {
                    Ok(Application::commit_local_task_draft_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_deliverable_revision(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::DeliverableRevision,
            |pending| match pending {
                PendingApplicationMutationV4::DeliverableRevise { workspace, preview } => {
                    Ok(Application::commit_deliverable_revision_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_review_disposition(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationMutationApprovalErrorV4> {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ReviewDisposition,
            |pending| match pending {
                PendingApplicationMutationV4::ReviewDisposition { workspace, preview } => {
                    Ok(Application::commit_review_disposition_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                        consent,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    pub fn commit_export_prepare(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
        consent: Option<PrivateExportConsent>,
    ) -> Result<ActionReceipt<ApplicationFlowExportReadModelV3>, ApplicationMutationApprovalErrorV4>
    {
        self.commit(
            root,
            application_id,
            preview_token,
            preview_sha256,
            approved,
            ApprovalKind::ExportPrepare,
            |pending| match pending {
                PendingApplicationMutationV4::ExportPrepare { workspace, preview } => {
                    Ok(Application::commit_export_prepare_v4(
                        &workspace,
                        &preview.context.application_id,
                        preview.request,
                        preview.preview_sha256,
                        consent,
                    ))
                }
                _ => Err(ApplicationMutationApprovalErrorV4::BindingMismatch),
            },
        )
    }

    fn insert<T, F>(
        &self,
        root: &Path,
        kind: ApprovalKind,
        application_id: &ApplicationId,
        receipt: ActionReceipt<ApplicationMutationPreviewV4<T>>,
        pending: F,
    ) -> Result<ApplicationMutationApprovalPreviewV4<T>, ApplicationMutationApprovalErrorV4>
    where
        T: Clone,
        F: FnOnce(PathBuf, ApplicationMutationPreviewV4<T>) -> PendingApplicationMutationV4,
    {
        let preview = receipt.data.clone();
        let scope = mutation_scope(root, application_id, &preview.context)?;
        let workspace = scope.workspace.clone();
        let lease = self.broker.insert(
            ApprovalBinding::new(
                kind,
                scope,
                Some(application_id.to_string()),
                ApprovalSourceVersion::RevisionAndSnapshot {
                    revision: preview.context.application_revision,
                    snapshot_sha256: preview.preview_sha256.clone(),
                },
            ),
            pending(workspace, preview),
        )?;
        Ok(ApplicationMutationApprovalPreviewV4 {
            preview_token: lease.token,
            expires_at_unix_ms: lease.expires_at_unix_ms,
            remaining_ttl_seconds: lease.remaining_ttl_seconds,
            preview: receipt,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn commit<R, F>(
        &self,
        root: &Path,
        application_id: &ApplicationId,
        preview_token: &str,
        preview_sha256: &Sha256Digest,
        approved: bool,
        kind: ApprovalKind,
        operation: F,
    ) -> Result<ActionReceipt<R>, ApplicationMutationApprovalErrorV4>
    where
        F: FnOnce(
            PendingApplicationMutationV4,
        ) -> Result<
            Result<ActionReceipt<R>, ApplicationError>,
            ApplicationMutationApprovalErrorV4,
        >,
    {
        let current = Application::application_model_v4(root, application_id.as_str())?.data;
        let resource_context = resource_context(&current);
        let scope = mutation_scope(root, application_id, &resource_context)?;
        let grant = self.broker.take(preview_token, kind, &scope)?;
        if !approved {
            self.broker.resolve(grant, ApprovalDisposition::Consume)?;
            return Err(ApplicationMutationApprovalErrorV4::Denied);
        }
        let binding_matches = grant.binding().application_id.as_deref()
            == Some(application_id.as_str())
            && grant.binding().source
                == ApprovalSourceVersion::RevisionAndSnapshot {
                    revision: resource_context.application_revision,
                    snapshot_sha256: preview_sha256.clone(),
                };
        if !binding_matches {
            self.broker.resolve(grant, ApprovalDisposition::Consume)?;
            return Err(ApplicationMutationApprovalErrorV4::BindingMismatch);
        }
        let result = match operation(grant.payload().clone()) {
            Ok(result) => result,
            Err(error) => {
                self.broker.resolve(grant, ApprovalDisposition::Consume)?;
                return Err(error);
            }
        };
        match result {
            Ok(receipt) => {
                self.broker.resolve(grant, ApprovalDisposition::Consume)?;
                Ok(receipt)
            }
            Err(error) => {
                let disposition = approval_disposition_for_application_error(&error);
                self.broker.resolve(grant, disposition)?;
                Err(error.into())
            }
        }
    }
}

impl Application {
    pub fn preview_requirement_extraction_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementExtractRequestV4,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationRequirementExtractRequestV4>>,
        ApplicationError,
    > {
        require_requirement_source_consent(root, &request.source, consent)?;
        let (_, context) = validate_mutation(root, application_id, |service, pack| {
            service.validate_requirement_extraction(pack, application_id, &request)
        })?;
        mutation_preview(
            "requirement.extract.preview",
            context,
            request.clone(),
            vec![format!(
                "Add {} exact Source-bound Requirement proposal(s)",
                request.requirements.len()
            )],
        )
    }

    pub fn preview_source_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationSourceReviseRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationSourceReviseRequestV4>>,
        ApplicationError,
    > {
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let (current, impact) =
            ApplicationMutationServiceV4::new(&mut workspace.database, &workspace.blobs)
                .preview_source_revision(&pack, application_id, &request)?;
        let mut changes = Vec::new();
        if let Some(impact) = impact {
            let reference = &impact
                .projected_snapshot
                .requirements
                .iter()
                .find(|item| request.requirements.contains_key(&item.id))
                .expect("validated Source Requirement set")
                .source_span
                .content;
            changes.push(format!("Revise Source {} from revision {} to {} (SHA-256 {}); preserve original bytes and history",
                request.source.id, request.source.revision.get(), reference.revision.get(), reference.sha256));
            changes.extend(request.requirements.keys().map(|id| {
                format!("Rebind Requirement {id} to the new Source and return it to proposed")
            }));
            append_stale_changes(&mut changes, &impact);
        }
        let unchanged = changes.is_empty();
        let mut receipt = mutation_preview(
            "source.revise.preview",
            resource_context(&current),
            request,
            changes,
        )?;
        if unchanged {
            receipt.status = "unchanged".to_owned();
            receipt.summary =
                "Source and Requirements already match; no approval or mutation needed".to_owned();
        }
        Ok(receipt)
    }

    pub fn preview_requirement_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementReviseRequestV4,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationRequirementReviseRequestV4>>,
        ApplicationError,
    > {
        require_requirement_source_consent(root, &request.source, consent)?;
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let (current, impact) =
            ApplicationMutationServiceV4::new(&mut workspace.database, &workspace.blobs)
                .preview_requirement_revision(&pack, application_id, &request)?;
        // Bind exact semantic impact; repository-owned commit timestamps are assigned at commit.
        let mut changes = Vec::new();
        if let Some(impact) = impact {
            let requirement = impact
                .projected_snapshot
                .requirements
                .iter()
                .find(|requirement| requirement.id == request.requirement_id)
                .expect("validated Requirement revision");
            changes.push(format!(
                "Revise Requirement {} to revision {}; clear its decision to proposed",
                requirement.id,
                requirement.revision.get()
            ));
            if impact.projected_snapshot.opportunity.revision
                != current.snapshot.opportunity.revision
            {
                changes.push(format!(
                    "Add Source {} to Opportunity {} revision {}",
                    request.source.id,
                    impact.projected_snapshot.opportunity.id,
                    impact.projected_snapshot.opportunity.revision.get()
                ));
            }
            append_stale_changes(&mut changes, &impact);
        }
        let unchanged = changes.is_empty();
        let mut receipt = mutation_preview(
            "requirement.revise.preview",
            resource_context(&current),
            request,
            changes,
        )?;
        if unchanged {
            receipt.status = "unchanged".to_owned();
            receipt.summary =
                "Requirement already matches the requested content; no approval or mutation needed"
                    .to_owned();
        }
        Ok(receipt)
    }

    pub fn preview_requirement_confirmation_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementConfirmRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationRequirementConfirmRequestV4>>,
        ApplicationError,
    > {
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let (stored, impact) =
            ApplicationMutationServiceV4::new(&mut workspace.database, &workspace.blobs)
                .preview_requirement_confirmation(&pack, application_id, &request)?;
        let mut changes = vec![format!(
            "Decide {} proposed Requirement(s); preserve existing decisions",
            request.decisions.len()
        )];
        append_stale_changes(&mut changes, &impact);
        mutation_preview(
            "requirement.confirm.preview",
            resource_context(&stored),
            request,
            changes,
        )
    }

    pub fn preview_plan_proposal_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanProposeRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationPlanProposeRequestV4>>,
        ApplicationError,
    > {
        let (stored, context) = validate_mutation(root, application_id, |service, pack| {
            service.validate_plan_proposal(pack, application_id, &request)
        })?;
        let change = match stored.snapshot.plan.as_ref() {
            Some(plan) => format!(
                "Rebuild stale Plan {} as draft revision {} with {} Deliverable selection(s); clear its prior confirmation and preserve stale material history",
                plan.id,
                plan.revision.get().checked_add(1).ok_or_else(
                    || ApplicationError::InvalidInput("Plan revision overflow".to_owned())
                )?,
                request.deliverables.len()
            ),
            None => format!(
                "Create one draft Plan with {} Deliverable selection(s)",
                request.deliverables.len()
            ),
        };
        mutation_preview("plan.propose.preview", context, request, vec![change])
    }

    pub fn preview_plan_confirmation_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanConfirmRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationPlanConfirmRequestV4>>,
        ApplicationError,
    > {
        let (_, context) = validate_mutation(root, application_id, |service, pack| {
            service.validate_plan_confirmation(pack, application_id, &request)
        })?;
        mutation_preview(
            "plan.confirm.preview",
            context,
            request,
            vec!["Record explicit user authority on the current draft Plan".to_owned()],
        )
    }

    fn preview_local_task_draft_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: LocalTaskDraftRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<LocalTaskDraftRequestV4>>,
        ApplicationError,
    > {
        let draft =
            Self::preview_deliverable_draft_v4(root, application_id, request.compose.clone())?;
        mutation_preview(
            "local-task.draft.preview",
            draft.data.context,
            request,
            draft.data.changes,
        )
    }

    fn commit_local_task_draft_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: LocalTaskDraftRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_local_task_draft_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let workspace_root = workspace.paths.root.clone();
        let committed = ApplicationFlowServiceV3::new(
            &mut workspace.database,
            &workspace.blobs,
            &workspace_root,
        )
        .compose_local_task_with_actor(
            &pack,
            application_id,
            request,
            ActorKind::HostAgent,
        )?;
        Ok(ActionReceipt::new(
            "deliverable.draft.commit",
            "review-required",
            "Committed the exact local task candidate as private Deliverable drafts",
            committed.commit.stored,
        ))
    }

    pub fn preview_deliverable_draft_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowComposeRequestV3,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationFlowComposeRequestV3>>,
        ApplicationError,
    > {
        let (_, context) = validate_mutation(root, application_id, |service, pack| {
            service.validate_deliverable_draft(pack, application_id, &request)
        })?;
        mutation_preview(
            "deliverable.draft.preview",
            context,
            request.clone(),
            vec![format!(
                "Create {} private Deliverable body/bodies for review",
                request.deliverables.len()
            )],
        )
    }

    pub fn preview_deliverable_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationDeliverableReviseRequestV4,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationDeliverableReviseRequestV4>>,
        ApplicationError,
    > {
        let (_, context) = validate_mutation(root, application_id, |service, pack| {
            service.validate_deliverable_revision(pack, application_id, &request)
        })?;
        mutation_preview(
            "deliverable.revise.preview",
            context,
            request.clone(),
            vec![format!(
                "Replace private content for Deliverable {}",
                request.deliverable_id
            )],
        )
    }

    pub fn audit_deliverables_v4(
        root: &Path,
        application_id: &ApplicationId,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<ApplicationFlowReviewReadModelV3>, ApplicationError> {
        let reviewed = Self::review_application_flow_v3(root, application_id.as_str(), consent)?;
        Ok(ActionReceipt::new(
            "deliverable.audit",
            "private-content-available",
            "Loaded exact current Deliverable bodies after explicit private-read consent",
            reviewed.data,
        ))
    }

    pub fn inspect_review_v4(
        root: &Path,
        application_id: &ApplicationId,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<ApplicationFlowReviewReadModelV3>, ApplicationError> {
        let reviewed = Self::review_application_flow_v3(root, application_id.as_str(), consent)?;
        Ok(ActionReceipt::new(
            "review.inspect",
            "private-content-available",
            "Loaded the exact current Deliverables for evidence-bound review",
            reviewed.data,
        ))
    }

    pub fn preview_review_disposition_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowApproveRequestV3,
        consent: Option<PrivateReadConsent>,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationFlowApproveRequestV3>>,
        ApplicationError,
    > {
        if consent.is_none() {
            return Err(private_read_required(
                "Review disposition preview reads the current private Deliverable bodies",
            ));
        }
        Self::inspect_review_v4(root, application_id, consent)?;
        review_disposition_preview(root, application_id, request)
    }

    pub fn preview_export_prepare_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowExportRequestV3,
        consent: Option<PrivateExportConsent>,
    ) -> Result<
        ActionReceipt<ApplicationMutationPreviewV4<ApplicationFlowExportRequestV3>>,
        ApplicationError,
    > {
        if consent.is_none() {
            return Err(private_export_required());
        }
        export_prepare_preview(root, application_id, request)
    }

    fn commit_requirement_confirmation_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementConfirmRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_requirement_confirmation_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.confirm_requirements(pack, application_id, request),
            "requirement.confirm.commit",
            "confirmed",
        )
    }

    fn commit_requirement_extraction_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementExtractRequestV4,
        expected_preview_sha256: Sha256Digest,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_requirement_extraction_v4(
                root,
                application_id,
                request.clone(),
                consent,
            )?
            .data
            .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.extract_requirements(pack, application_id, request),
            "requirement.extract.commit",
            "proposed",
        )
    }

    fn commit_source_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationSourceReviseRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_source_revision_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.revise_source(pack, application_id, request),
            "source.revise.commit",
            "proposed",
        )
    }

    fn commit_requirement_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationRequirementReviseRequestV4,
        expected_preview_sha256: Sha256Digest,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_requirement_revision_v4(root, application_id, request.clone(), consent)?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.revise_requirement(pack, application_id, request),
            "requirement.revise.commit",
            "proposed",
        )
    }

    fn commit_plan_proposal_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanProposeRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_plan_proposal_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.propose_plan(pack, application_id, request),
            "plan.propose.commit",
            "proposed",
        )
    }

    fn commit_plan_confirmation_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationPlanConfirmRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_plan_confirmation_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.confirm_plan(pack, application_id, request),
            "plan.confirm.commit",
            "confirmed",
        )
    }

    fn commit_deliverable_draft_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowComposeRequestV3,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_deliverable_draft_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let workspace_root = workspace.paths.root.clone();
        let committed = ApplicationFlowServiceV3::new(
            &mut workspace.database,
            &workspace.blobs,
            &workspace_root,
        )
        .compose_with_actor(&pack, application_id, request, ActorKind::HostAgent)?;
        Ok(ActionReceipt::new(
            "deliverable.draft.commit",
            "review-required",
            "Committed reviewed private Deliverable drafts",
            committed.commit.stored,
        ))
    }

    fn commit_deliverable_revision_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationDeliverableReviseRequestV4,
        expected_preview_sha256: Sha256Digest,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        ensure_preview(
            Self::preview_deliverable_revision_v4(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        commit_mutation(
            root,
            application_id,
            |service, pack| service.revise_deliverable(pack, application_id, request),
            "deliverable.revise.commit",
            "review-required",
        )
    }

    fn commit_review_disposition_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowApproveRequestV3,
        expected_preview_sha256: Sha256Digest,
        consent: Option<PrivateReadConsent>,
    ) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError> {
        if consent.is_none() {
            return Err(private_read_required(
                "Review disposition commit requires the reviewed private-read consent",
            ));
        }
        ensure_preview(
            review_disposition_preview(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let workspace_root = workspace.paths.root.clone();
        let committed = ApplicationFlowServiceV3::new(
            &mut workspace.database,
            &workspace.blobs,
            &workspace_root,
        )
        .approve_with_actor(&pack, application_id, request, ActorKind::HostAgent)?;
        Ok(ActionReceipt::new(
            "review.disposition.commit",
            "approved",
            "Committed the exact approved review disposition",
            committed.commit.stored,
        ))
    }

    fn commit_export_prepare_v4(
        root: &Path,
        application_id: &ApplicationId,
        request: ApplicationFlowExportRequestV3,
        expected_preview_sha256: Sha256Digest,
        consent: Option<PrivateExportConsent>,
    ) -> Result<ActionReceipt<ApplicationFlowExportReadModelV3>, ApplicationError> {
        if consent.is_none() {
            return Err(private_export_required());
        }
        ensure_preview(
            export_prepare_preview(root, application_id, request.clone())?
                .data
                .preview_sha256,
            expected_preview_sha256,
        )?;
        let pack = exact_pack(root, application_id)?;
        let mut workspace = open_workspace_v4(root)?;
        let workspace_root = workspace.paths.root.clone();
        let mut executor = EmbeddedTypstCompiler::new();
        let exported = ApplicationFlowServiceV3::new(
            &mut workspace.database,
            &workspace.blobs,
            &workspace_root,
        )
        .export_with_actor(
            &pack,
            application_id,
            request.expected_revision,
            &request.destination,
            ActorKind::HostAgent,
            &mut executor,
        )?;
        Ok(ActionReceipt::new(
            "export.prepare.commit",
            "exported",
            "Rendered and exported the exact approved local artifacts; submission performed: no",
            exported,
        ))
    }
}

fn review_disposition_preview(
    root: &Path,
    application_id: &ApplicationId,
    request: ApplicationFlowApproveRequestV3,
) -> Result<
    ActionReceipt<ApplicationMutationPreviewV4<ApplicationFlowApproveRequestV3>>,
    ApplicationError,
> {
    let pack = exact_pack(root, application_id)?;
    let mut workspace = open_workspace_v4(root)?;
    let workspace_root = workspace.paths.root.clone();
    let stored =
        ApplicationFlowServiceV3::new(&mut workspace.database, &workspace.blobs, &workspace_root)
            .validate_approval(&pack, application_id, request.expected_revision)?;
    let count = stored.snapshot.deliverables.len();
    mutation_preview(
        "review.disposition.preview",
        resource_context(&stored),
        request,
        vec![format!(
            "Approve {count} exact current Deliverable disposition(s)"
        )],
    )
}

fn export_prepare_preview(
    root: &Path,
    application_id: &ApplicationId,
    request: ApplicationFlowExportRequestV3,
) -> Result<
    ActionReceipt<ApplicationMutationPreviewV4<ApplicationFlowExportRequestV3>>,
    ApplicationError,
> {
    if request.application_id != *application_id {
        return Err(ApplicationError::InvalidInput(
            "Export request does not match the selected Application".to_owned(),
        ));
    }
    let pack = exact_pack(root, application_id)?;
    let mut workspace = open_workspace_v4(root)?;
    let workspace_root = workspace.paths.root.clone();
    let stored =
        ApplicationFlowServiceV3::new(&mut workspace.database, &workspace.blobs, &workspace_root)
            .validate_export(
            &pack,
            application_id,
            request.expected_revision,
            &request.destination,
        )?;
    let count = stored.snapshot.deliverables.len();
    mutation_preview(
        "export.prepare.preview",
        resource_context(&stored),
        request.clone(),
        vec![format!(
            "Render {count} approved Deliverable(s) to {}; submission performed: no",
            request.destination
        )],
    )
}

fn private_read_required(message: &str) -> ApplicationError {
    ApplicationError::ConsentRequired {
        message: message.to_owned(),
        remediation: canisend_contracts::NextAction {
            action: "grant private read consent".to_owned(),
            description: "Review the exact Application snapshot and authorize this local-only read"
                .to_owned(),
        },
    }
}

fn private_export_required() -> ApplicationError {
    ApplicationError::ConsentRequired {
        message: "Export preview and commit require explicit private-export consent".to_owned(),
        remediation: canisend_contracts::NextAction {
            action: "grant private export consent".to_owned(),
            description: "Review the exact destination and authorize this local-only export"
                .to_owned(),
        },
    }
}

fn validate_mutation<F>(
    root: &Path,
    application_id: &ApplicationId,
    operation: F,
) -> Result<
    (
        StoredApplicationModelV3,
        crate::ApplicationResourceContextV4,
    ),
    ApplicationError,
>
where
    F: FnOnce(
        &mut ApplicationMutationServiceV4<'_>,
        &canisend_core::VerifiedWorkflowPackBundle,
    ) -> Result<StoredApplicationModelV3, canisend_store::StoreError>,
{
    let pack = exact_pack(root, application_id)?;
    let mut workspace = open_workspace_v4(root)?;
    let stored = operation(
        &mut ApplicationMutationServiceV4::new(&mut workspace.database, &workspace.blobs),
        &pack,
    )?;
    let context = resource_context(&stored);
    Ok((stored, context))
}

fn append_stale_changes(
    changes: &mut Vec<String>,
    impact: &canisend_store::ApplicationModelUpdatePreviewV3,
) {
    if let Some(plan) = impact.projected_snapshot.plan.as_ref()
        && impact.stale_plan_ids.contains(&plan.id)
    {
        changes.push(format!(
            "Mark Plan {} revision {} stale",
            plan.id,
            plan.revision.get()
        ));
    }
    for deliverable in &impact.projected_snapshot.deliverables {
        if impact.stale_deliverable_ids.contains(&deliverable.id) {
            changes.push(format!(
                "Mark Deliverable {} revision {} stale",
                deliverable.id,
                deliverable.revision.get()
            ));
        }
    }
}

fn require_requirement_source_consent(
    root: &Path,
    reference: &canisend_contracts::ContentRevisionReferenceV3,
    consent: Option<PrivateReadConsent>,
) -> Result<(), ApplicationError> {
    let mut workspace = open_workspace_v4(root)?;
    let source = ApplicationAssociationServiceV4::new(&mut workspace.database, &workspace.blobs)
        .source(&reference.id, reference.revision)?;
    let requires_private_read = matches!(
        source.kind,
        WorkspaceSourceKindV4::LocalFile | WorkspaceSourceKindV4::TextPdf
    ) && source.privacy != PrivacyClassification::Public;
    if requires_private_read && consent.is_none() {
        return Err(ApplicationError::ConsentRequired {
            message: "Requirement validation reads an explicitly selected private Source"
                .to_owned(),
            remediation: canisend_contracts::NextAction {
                action: "grant private read consent".to_owned(),
                description: "Review the exact Source revision and authorize Requirement validation for this Application"
                    .to_owned(),
            },
        });
    }
    Ok(())
}

fn commit_mutation<F>(
    root: &Path,
    application_id: &ApplicationId,
    operation: F,
    operation_id: &'static str,
    status: &'static str,
) -> Result<ActionReceipt<StoredApplicationModelV3>, ApplicationError>
where
    F: FnOnce(
        &mut ApplicationMutationServiceV4<'_>,
        &canisend_core::VerifiedWorkflowPackBundle,
    ) -> Result<ApplicationModelCommitResultV3, canisend_store::StoreError>,
{
    let pack = exact_pack(root, application_id)?;
    let mut workspace = open_workspace_v4(root)?;
    let committed = operation(
        &mut ApplicationMutationServiceV4::new(&mut workspace.database, &workspace.blobs),
        &pack,
    )?;
    Ok(ActionReceipt::new(
        operation_id,
        status,
        "Committed the exact approved Application mutation",
        committed.stored,
    ))
}

fn mutation_preview<T: Clone + Serialize>(
    operation: &'static str,
    context: crate::ApplicationResourceContextV4,
    request: T,
    changes: Vec<String>,
) -> Result<ActionReceipt<ApplicationMutationPreviewV4<T>>, ApplicationError> {
    let preview_sha256 = digest(&(
        "canisend.application-mutation-preview/v4",
        operation,
        &context,
        &request,
        &changes,
    ))?;
    Ok(ActionReceipt::new(
        operation,
        "previewed",
        "Validated an exact Application mutation without authoritative mutation",
        ApplicationMutationPreviewV4 {
            context,
            request,
            preview_sha256,
            changes,
            submission_performed: false,
        },
    ))
}

fn mutation_scope(
    root: &Path,
    application_id: &ApplicationId,
    context: &crate::ApplicationResourceContextV4,
) -> Result<ApprovalScope, ApplicationError> {
    if context.application_id != *application_id {
        return Err(ApplicationError::InvalidInput(
            "Application mutation context does not match the selected Application".to_owned(),
        ));
    }
    // Intake selects a Pack by ID. Existing approvals must retain the verified snapshot binding.
    let workspace = Application::workspace_status_v4(root)?.data;
    resolve_exact_pack(&context.pack)?;
    Ok(ApprovalScope {
        workspace: workspace.path,
        workspace_id: workspace.status.workspace_id,
        pack: context.pack.clone(),
    })
}

fn exact_pack(
    root: &Path,
    application_id: &ApplicationId,
) -> Result<canisend_core::VerifiedWorkflowPackBundle, ApplicationError> {
    let stored = Application::application_model_v4(root, application_id.as_str())?.data;
    resolve_exact_pack(&stored.snapshot.pack).cloned()
}

fn resource_context(stored: &StoredApplicationModelV3) -> crate::ApplicationResourceContextV4 {
    crate::ApplicationResourceContextV4 {
        application_id: stored.snapshot.application.id.clone(),
        pack: stored.snapshot.pack.clone(),
        application_revision: stored.snapshot.application.revision,
        snapshot_sha256: stored.snapshot_sha256.clone(),
    }
}

fn ensure_preview(actual: Sha256Digest, expected: Sha256Digest) -> Result<(), ApplicationError> {
    if actual != expected {
        return Err(ApplicationError::InvalidInput(
            "Application mutation preview is stale or differs from the reviewed request".to_owned(),
        ));
    }
    Ok(())
}

fn digest<T: Serialize>(value: &T) -> Result<Sha256Digest, ApplicationError> {
    let bytes = serde_json::to_vec(value).map_err(|error| {
        ApplicationError::InvalidInput(format!("could not encode Application preview: {error}"))
    })?;
    Sha256Digest::try_new(hex::encode(Sha256::digest(bytes)))
        .map_err(|error| ApplicationError::InvalidInput(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::{
        collections::BTreeMap,
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    use canisend_contracts::{
        ExecutionMode, PlanStateV3, PlannedDeliverableDispositionV3, RequirementPriorityV3,
        Revision, WorkflowPackId, WorkflowPackItemId,
    };
    use canisend_store::{
        ApplicationFlowCreateRequestV3, ApplicationFlowDeliverableDraftV3,
        ApplicationFlowPlannedDeliverableV3, ApplicationFlowRequirementDraftV3,
    };

    use super::*;
    use crate::{
        ApplicationFlowCreateRequestV4, GENERIC_APPLICATION_WORKFLOW_PACK_ID,
        LocalFileIntakeCommitRequestV4, LocalFileIntakePreviewRequestV4,
    };

    static NEXT: AtomicU64 = AtomicU64::new(1);

    fn root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "canisend-application-mutations-v4-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn structured_fixture_text(text: &str) -> String {
        serde_json::json!({"format":"canisend.deliverable-document/v3", "fields":[],
            "sections":[{"id":"body","heading":null,"body":{"text":text,
                "role":"non-factual","evidence":[],"requirements":[]}}],"unresolved_fields":[]})
        .to_string()
    }

    fn item(value: &str) -> WorkflowPackItemId {
        WorkflowPackItemId::try_new(value).expect("Pack item ID")
    }

    fn create_application(root: &Path, title: &str) -> StoredApplicationModelV3 {
        Application::create_application_flow_v4(
            root,
            ApplicationFlowCreateRequestV4 {
                pack_id: WorkflowPackId::try_new(GENERIC_APPLICATION_WORKFLOW_PACK_ID)
                    .expect("Pack ID"),
                application: ApplicationFlowCreateRequestV3 {
                    title: title.to_owned(),
                    opportunity_metadata: Default::default(),
                    application_metadata: Default::default(),
                    source_text: "Provide one concise narrative.\nUse reviewed evidence."
                        .to_owned(),
                    requirements: vec![
                        ApplicationFlowRequirementDraftV3 {
                            category: item("format"),
                            statement: "Provide one concise narrative.".to_owned(),
                            priority: RequirementPriorityV3::Mandatory,
                            start_byte: 0,
                            end_byte: 30,
                        },
                        ApplicationFlowRequirementDraftV3 {
                            category: item("format"),
                            statement: "Use reviewed evidence.".to_owned(),
                            priority: RequirementPriorityV3::Recommended,
                            start_byte: 31,
                            end_byte: 53,
                        },
                    ],
                },
            },
        )
        .expect("create Application")
        .data
        .stored
    }

    fn source_revision_request(
        current: &StoredApplicationModelV3,
    ) -> ApplicationSourceReviseRequestV4 {
        ApplicationSourceReviseRequestV4 {
            expected_revision: current.snapshot.application.revision,
            source: current.snapshot.requirements[0].source_span.content.clone(),
            text: "Provide one concise narrative.\nUse reviewed evidence.".to_owned(),
            requirements: current
                .snapshot
                .requirements
                .iter()
                .map(|item| {
                    (
                        item.id.clone(),
                        ApplicationFlowRequirementDraftV3 {
                            category: item.category.clone(),
                            statement: item.statement.clone(),
                            priority: item.priority,
                            start_byte: item.source_span.start_byte,
                            end_byte: item.source_span.end_byte,
                        },
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn source_revision_preserves_history_and_rolls_back_partial_writes() {
        let root = root();
        Application::initialize_workspace_v4(&root).unwrap();
        let created = create_application(&root, "Source revision");
        let other = create_application(&root, "Unrelated Application");
        let id = &created.snapshot.application.id;
        let broker = ApplicationMutationApprovalBrokerV4::default();
        let mut request = source_revision_request(&created);
        assert!(matches!(
            broker
                .preview_source_revision(&root, id, request.clone())
                .unwrap(),
            ApplicationSourceRevisionPreviewV4::Unchanged { .. }
        ));
        request.text.push_str("\nNew context.");
        for invalid in [0, 1, 2] {
            let mut bad = request.clone();
            match invalid {
                0 => {
                    bad.requirements.pop_first();
                }
                1 => bad.requirements.values_mut().next().unwrap().end_byte = u64::MAX,
                _ => bad.source.sha256 = Sha256Digest::try_new("0".repeat(64)).unwrap(),
            }
            assert!(broker.preview_source_revision(&root, id, bad).is_err());
        }
        let preview = || {
            let ApplicationSourceRevisionPreviewV4::Approval(value) = broker
                .preview_source_revision(&root, id, request.clone())
                .unwrap()
            else {
                panic!("changed Source needs approval")
            };
            value
        };
        let commit =
            |value: &ApplicationMutationApprovalPreviewV4<ApplicationSourceReviseRequestV4>,
             approve| {
                broker.commit_source_revision(
                    &root,
                    id,
                    &value.preview_token,
                    &value.preview.data.preview_sha256,
                    approve,
                )
            };
        let denied = preview();
        assert!(commit(&denied, false).is_err());
        assert!(commit(&denied, true).is_err());
        let stale = preview();
        let mut workspace = open_workspace_v4(&root).unwrap();
        let original = canisend_store::ApplicationAssociationServiceV4::new(
            &mut workspace.database,
            &workspace.blobs,
        )
        .source(&request.source.id, request.source.revision)
        .unwrap();
        let original_bytes = workspace
            .blobs
            .read_verified(&original.original_sha256, 4096)
            .unwrap();
        let audit_count = |database: &Path| {
            rusqlite::Connection::open(database)
                .unwrap()
                .query_row("SELECT COUNT(*) FROM audit_events", [], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap()
        };
        let audits_before = audit_count(&workspace.paths.database);
        // Fail after the Source has been written inside the Application transaction.
        rusqlite::Connection::open(&workspace.paths.database)
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER reject_source_fixture BEFORE INSERT ON application_v4_revisions
             BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;",
            )
            .unwrap();
        drop(workspace);
        assert!(commit(&preview(), true).is_err());
        assert_eq!(
            Application::application_model_v4(&root, id.as_str())
                .unwrap()
                .data,
            created
        );
        let mut workspace = open_workspace_v4(&root).unwrap();
        let associations = canisend_store::ApplicationAssociationServiceV4::new(
            &mut workspace.database,
            &workspace.blobs,
        );
        assert_eq!(
            associations.source_associations(id).unwrap()[0].source,
            request.source
        );
        assert!(!associations.source_associations(id).unwrap()[0].stale);
        assert!(
            associations
                .source(&request.source.id, Revision::try_new(2).unwrap())
                .is_err()
        );
        assert_eq!(audit_count(&workspace.paths.database), audits_before);
        rusqlite::Connection::open(&workspace.paths.database)
            .unwrap()
            .execute_batch("DROP TRIGGER reject_source_fixture;")
            .unwrap();
        drop(workspace);
        let revised = commit(&preview(), true).unwrap().data;
        assert!(commit(&stale, true).is_err());
        assert_eq!(revised.snapshot.application.revision.get(), 2);
        for (old, new) in created
            .snapshot
            .requirements
            .iter()
            .zip(&revised.snapshot.requirements)
        {
            assert_eq!(old.id, new.id);
            assert_eq!(new.revision.get(), 2);
            assert_eq!(new.source_span.content.revision.get(), 2);
            assert_eq!(
                new.confirmation,
                canisend_contracts::RequirementConfirmationV3::Proposed
            );
        }
        assert_eq!(
            Application::application_model_v4(&root, id.as_str())
                .unwrap()
                .data,
            revised
        );
        assert_eq!(
            Application::application_model_v4(&root, other.snapshot.application.id.as_str())
                .unwrap()
                .data,
            other
        );
        let mut workspace = open_workspace_v4(&root).unwrap();
        let associations = canisend_store::ApplicationAssociationServiceV4::new(
            &mut workspace.database,
            &workspace.blobs,
        );
        assert_eq!(
            associations
                .source(&request.source.id, request.source.revision)
                .unwrap(),
            original
        );
        assert_eq!(
            associations.source_associations(id).unwrap()[0].source,
            revised.snapshot.requirements[0].source_span.content
        );
        assert_eq!(
            workspace
                .blobs
                .read_verified(&original.original_sha256, 4096)
                .unwrap(),
            original_bytes
        );
        drop(workspace);
        let mut rebased = source_revision_request(&revised);
        rebased.text = request.text.clone();
        assert!(matches!(
            broker
                .preview_source_revision(&root, id, rebased.clone())
                .unwrap(),
            ApplicationSourceRevisionPreviewV4::Unchanged { .. }
        ));
        rebased.text.push_str("\nAnother change.");
        let ApplicationSourceRevisionPreviewV4::Approval(pending) =
            broker.preview_source_revision(&root, id, rebased).unwrap()
        else {
            panic!("approval")
        };
        // A new link after preview must prevent silently changing another Application's Source.
        let mut workspace = open_workspace_v4(&root).unwrap();
        canisend_store::ApplicationAssociationServiceV4::new(
            &mut workspace.database,
            &workspace.blobs,
        )
        .associate_source(
            &other.snapshot.application.id,
            &revised.snapshot.requirements[0].source_span.content,
            None,
            ActorKind::User,
        )
        .unwrap();
        drop(workspace);
        assert!(commit(&pending, true).is_err());
        assert_eq!(
            Application::application_model_v4(&root, id.as_str())
                .unwrap()
                .data,
            revised
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn requirement_revision_rejects_invalid_source_span_category_and_identity() {
        let root = root();
        Application::initialize_workspace_v4(&root).unwrap();
        let created = create_application(&root, "Correction validation");
        let other = create_application(&root, "Other Application");
        let application_id = &created.snapshot.application.id;
        let original = &created.snapshot.requirements[0];
        let request = ApplicationRequirementReviseRequestV4 {
            expected_revision: created.snapshot.application.revision,
            requirement_id: original.id.clone(),
            source: original.source_span.content.clone(),
            requirement: ApplicationFlowRequirementDraftV3 {
                category: original.category.clone(),
                statement: original.statement.clone(),
                priority: RequirementPriorityV3::Recommended,
                start_byte: original.source_span.start_byte,
                end_byte: original.source_span.end_byte,
            },
        };
        let mut invalid = Vec::new();
        let mut bad = request.clone();
        bad.requirement.end_byte = u64::MAX;
        invalid.push(bad);
        let mut bad = request.clone();
        bad.requirement.statement = "unsupported claim".to_owned();
        invalid.push(bad);
        let mut bad = request.clone();
        bad.requirement.category = item("unknown-category");
        invalid.push(bad);
        let mut bad = request.clone();
        bad.source.sha256 = Sha256Digest::try_new("0".repeat(64)).unwrap();
        invalid.push(bad);
        let mut bad = request.clone();
        bad.source.revision = canisend_contracts::Revision::try_new(2).unwrap();
        invalid.push(bad);
        let mut bad = request.clone();
        bad.source = other.snapshot.requirements[0].source_span.content.clone();
        invalid.push(bad);
        let mut bad = request.clone();
        bad.requirement_id = other.snapshot.requirements[0].id.clone();
        invalid.push(bad);
        let broker = ApplicationMutationApprovalBrokerV4::default();
        for request in invalid {
            assert!(
                broker
                    .preview_requirement_revision(&root, application_id, request, None)
                    .is_err()
            );
        }
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .unwrap()
                .data,
            created
        );
        assert_eq!(
            Application::application_model_v4(&root, other.snapshot.application.id.as_str())
                .unwrap()
                .data,
            other
        );
        // An explicitly associated second Source is valid; include the Opportunity change.
        let source = other.snapshot.requirements[0].source_span.content.clone();
        let mut workspace = open_workspace_v4(&root).unwrap();
        ApplicationAssociationServiceV4::new(&mut workspace.database, &workspace.blobs)
            .associate_source(application_id, &source, None, ActorKind::User)
            .unwrap();
        drop(workspace);
        let request = ApplicationRequirementReviseRequestV4 {
            source: source.clone(),
            ..request
        };
        let ApplicationRequirementRevisionPreviewV4::Approval(preview) = broker
            .preview_requirement_revision(&root, application_id, request, None)
            .unwrap()
        else {
            panic!("rebound Source needs approval")
        };
        assert_eq!(preview.preview.data.changes.len(), 2);
        assert!(preview.preview.data.changes[1].contains(source.id.as_str()));
        let after = broker
            .commit_requirement_revision(
                &root,
                application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                None,
            )
            .unwrap()
            .data;
        assert_eq!(after.snapshot.requirements[0].source_span.content, source);
        assert!(after.snapshot.opportunity.source_ids.contains(&source.id));
        let archived = Application::archive_application(
            &root,
            other.snapshot.application.id.as_str(),
            crate::ApplicationArchiveRequest {
                expected_revision: other.snapshot.application.revision,
                reason: "test-archive-before-confirm".to_owned(),
            },
        )
        .unwrap()
        .data
        .stored;
        let error = broker
            .preview_requirement_confirmation(
                &root,
                &archived.snapshot.application.id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: archived.snapshot.application.revision,
                    decisions: archived
                        .snapshot
                        .requirements
                        .iter()
                        .map(|item| {
                            (
                                item.id.clone(),
                                canisend_store::RequirementDecisionV4::Confirm,
                            )
                        })
                        .collect(),
                },
            )
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("archived Applications cannot be changed")
        );
        assert_eq!(
            Application::application_model_v4(&root, archived.snapshot.application.id.as_str())
                .unwrap()
                .data,
            archived
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn requirement_extraction_adds_only_reviewed_proposals_from_an_exact_source() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let created = create_application(&root, "Extract Requirements");
        let application_id = created.snapshot.application.id.clone();
        let source = created.snapshot.requirements[0].source_span.content.clone();
        let broker = ApplicationMutationApprovalBrokerV4::default();
        let preview = broker
            .preview_requirement_extraction(
                &root,
                &application_id,
                ApplicationRequirementExtractRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    source,
                    requirements: vec![ApplicationFlowRequirementDraftV3 {
                        category: item("format"),
                        statement: "reviewed evidence".to_owned(),
                        priority: RequirementPriorityV3::Mandatory,
                        start_byte: 35,
                        end_byte: 52,
                    }],
                },
                None,
            )
            .expect("extraction preview");
        assert_eq!(preview.preview.data.request.requirements.len(), 1);
        let committed = broker
            .commit_requirement_extraction(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                None,
            )
            .expect("extraction commit");
        assert_eq!(committed.data.snapshot.application.revision.get(), 2);
        assert_eq!(committed.data.snapshot.requirements.len(), 3);
        assert_eq!(
            committed.data.snapshot.requirements[2].statement,
            "reviewed evidence"
        );
        assert!(matches!(
            broker.commit_requirement_extraction(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                None,
            ),
            Err(ApplicationMutationApprovalErrorV4::Approval(
                ApprovalBrokerError::Missing
            ))
        ));
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn requirement_extraction_rejects_wrong_application_invalid_spans_and_stale_preview() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let first = create_application(&root, "First extraction");
        let second = create_application(&root, "Second extraction");
        let first_id = first.snapshot.application.id.clone();
        let second_id = second.snapshot.application.id.clone();
        let source = first.snapshot.requirements[0].source_span.content.clone();
        let broker = ApplicationMutationApprovalBrokerV4::default();
        let request =
            |statement: &str, start_byte, end_byte| ApplicationRequirementExtractRequestV4 {
                expected_revision: Revision::try_new(1).expect("revision"),
                source: source.clone(),
                requirements: vec![ApplicationFlowRequirementDraftV3 {
                    category: item("format"),
                    statement: statement.to_owned(),
                    priority: RequirementPriorityV3::Recommended,
                    start_byte,
                    end_byte,
                }],
            };

        assert!(
            broker
                .preview_requirement_extraction(
                    &root,
                    &second_id,
                    request("reviewed evidence", 35, 52),
                    None,
                )
                .is_err()
        );
        assert!(
            broker
                .preview_requirement_extraction(
                    &root,
                    &first_id,
                    request("invented statement", 35, 52),
                    None,
                )
                .is_err()
        );
        assert!(
            broker
                .preview_requirement_extraction(
                    &root,
                    &first_id,
                    request("Provide one concise narrative.", 0, 30),
                    None,
                )
                .is_err()
        );

        let stale = broker
            .preview_requirement_extraction(
                &root,
                &first_id,
                request("reviewed evidence", 35, 52),
                None,
            )
            .expect("stale preview");
        let winner = broker
            .preview_requirement_extraction(
                &root,
                &first_id,
                request("concise narrative", 12, 29),
                None,
            )
            .expect("winning preview");
        broker
            .commit_requirement_extraction(
                &root,
                &first_id,
                &winner.preview_token,
                &winner.preview.data.preview_sha256,
                true,
                None,
            )
            .expect("winning commit");
        assert!(matches!(
            broker.commit_requirement_extraction(
                &root,
                &first_id,
                &stale.preview_token,
                &stale.preview.data.preview_sha256,
                true,
                None,
            ),
            Err(ApplicationMutationApprovalErrorV4::BindingMismatch)
        ));
        let current = Application::application_model_v4(&root, first_id.as_str())
            .expect("current Application")
            .data;
        assert_eq!(current.snapshot.application.revision.get(), 2);
        assert_eq!(current.snapshot.requirements.len(), 3);
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn requirement_extraction_requires_consent_for_private_local_source_reads() {
        let root = root();
        let source_path = root.with_extension("private-source.txt");
        fs::write(
            &source_path,
            "Provide one concise narrative.\nUse reviewed evidence.",
        )
        .expect("write private Source");
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let request = LocalFileIntakePreviewRequestV4 {
            pack_id: WorkflowPackId::try_new(GENERIC_APPLICATION_WORKFLOW_PACK_ID)
                .expect("Pack ID"),
            title: "Private extraction".to_owned(),
            opportunity_metadata: Default::default(),
            application_metadata: Default::default(),
            path: source_path.clone(),
            requirement_category: item("format"),
            requirement_priority: RequirementPriorityV3::Mandatory,
        };
        let consent = PrivateReadConsent::granted_by_user();
        let preview =
            Application::preview_local_file_intake_v4(&root, request.clone(), Some(consent))
                .expect("local preview");
        let created = Application::commit_local_file_intake_v4(
            &root,
            LocalFileIntakeCommitRequestV4 {
                preview: request,
                expected_preview_sha256: preview.data.preview_sha256,
            },
            Some(consent),
        )
        .expect("local commit")
        .data
        .stored;
        let source_request = source_revision_request(&created);
        assert!(matches!(ApplicationMutationApprovalBrokerV4::default()
            .preview_source_revision(&root, &created.snapshot.application.id, source_request),
            Err(ApplicationMutationApprovalErrorV4::Application(ApplicationError::Store(
                canisend_store::StoreError::InvalidInput(message)))) if message.contains("pasted text only")));
        let application_id = created.snapshot.application.id;
        let mutation = ApplicationRequirementExtractRequestV4 {
            expected_revision: Revision::try_new(1).expect("revision"),
            source: created.snapshot.requirements[0].source_span.content.clone(),
            requirements: vec![ApplicationFlowRequirementDraftV3 {
                category: item("format"),
                statement: "concise narrative".to_owned(),
                priority: RequirementPriorityV3::Recommended,
                start_byte: 12,
                end_byte: 29,
            }],
        };
        let broker = ApplicationMutationApprovalBrokerV4::default();
        assert!(matches!(
            broker.preview_requirement_extraction(&root, &application_id, mutation.clone(), None),
            Err(ApplicationMutationApprovalErrorV4::Application(
                ApplicationError::ConsentRequired { .. }
            ))
        ));
        let revision = ApplicationRequirementReviseRequestV4 {
            expected_revision: mutation.expected_revision,
            requirement_id: created.snapshot.requirements[0].id.clone(),
            source: mutation.source.clone(),
            requirement: mutation.requirements[0].clone(),
        };
        assert!(matches!(
            broker.preview_requirement_revision(&root, &application_id, revision.clone(), None),
            Err(ApplicationMutationApprovalErrorV4::Application(
                ApplicationError::ConsentRequired { .. }
            ))
        ));
        let ApplicationRequirementRevisionPreviewV4::Approval(revised) = broker
            .preview_requirement_revision(&root, &application_id, revision, Some(consent))
            .expect("consented revision preview")
        else {
            panic!("changed request needs approval")
        };
        assert!(matches!(
            broker.commit_requirement_revision(
                &root,
                &application_id,
                &revised.preview_token,
                &revised.preview.data.preview_sha256,
                true,
                None,
            ),
            Err(ApplicationMutationApprovalErrorV4::Application(
                ApplicationError::ConsentRequired { .. }
            ))
        ));
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .unwrap()
                .data
                .snapshot
                .application
                .revision
                .get(),
            1
        );
        broker
            .preview_requirement_extraction(&root, &application_id, mutation, Some(consent))
            .expect("consented extraction preview");

        fs::remove_dir_all(root).expect("remove fixture");
        fs::remove_file(source_path).expect("remove private Source");
    }

    #[test]
    fn guarded_mutations_split_requirements_plan_and_deliverables_without_replay() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let created = create_application(&root, "Guarded workflow");
        let application_id = created.snapshot.application.id.clone();
        let broker = ApplicationMutationApprovalBrokerV4::default();

        let decisions = created
            .snapshot
            .requirements
            .iter()
            .enumerate()
            .map(|(index, requirement)| {
                (
                    requirement.id.clone(),
                    if index == 0 {
                        canisend_store::RequirementDecisionV4::Confirm
                    } else {
                        canisend_store::RequirementDecisionV4::Exclude
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let denied = broker
            .preview_requirement_confirmation(
                &root,
                &application_id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    decisions: decisions.clone(),
                },
            )
            .expect("denied preview");
        assert!(matches!(
            broker.commit_requirement_confirmation(
                &root,
                &application_id,
                &denied.preview_token,
                &denied.preview.data.preview_sha256,
                false,
            ),
            Err(ApplicationMutationApprovalErrorV4::Denied)
        ));
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .expect("unchanged")
                .data
                .snapshot
                .application
                .revision
                .get(),
            1
        );

        let requirement_preview = broker
            .preview_requirement_confirmation(
                &root,
                &application_id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    decisions,
                },
            )
            .expect("Requirement preview");
        let requirement_digest = requirement_preview.preview.data.preview_sha256.clone();
        let requirement_token = requirement_preview.preview_token.clone();
        let requirements = broker
            .commit_requirement_confirmation(
                &root,
                &application_id,
                &requirement_token,
                &requirement_digest,
                true,
            )
            .expect("Requirement commit");
        assert_eq!(requirements.data.snapshot.application.revision.get(), 2);
        assert!(
            broker
                .commit_requirement_confirmation(
                    &root,
                    &application_id,
                    &requirement_token,
                    &requirement_digest,
                    true,
                )
                .is_err()
        );

        let plan_preview = broker
            .preview_plan_proposal(
                &root,
                &application_id,
                ApplicationPlanProposeRequestV4 {
                    expected_revision: Revision::try_new(2).expect("revision"),
                    decision: item("proceed"),
                    deliverables: vec![ApplicationFlowPlannedDeliverableV3 {
                        kind: item("primary-document"),
                        disposition: PlannedDeliverableDispositionV3::Required,
                        rationale: "Required by the reviewed Source".to_owned(),
                        constraints: Vec::new(),
                        execution_mode: Some(ExecutionMode::HostAgent),
                    }],
                },
            )
            .expect("Plan preview");
        let plan = broker
            .commit_plan_proposal(
                &root,
                &application_id,
                &plan_preview.preview_token,
                &plan_preview.preview.data.preview_sha256,
                true,
            )
            .expect("Plan proposal");
        assert_eq!(
            plan.data.snapshot.plan.as_ref().expect("Plan").state,
            PlanStateV3::Draft
        );

        let confirmation_preview = broker
            .preview_plan_confirmation(
                &root,
                &application_id,
                ApplicationPlanConfirmRequestV4 {
                    expected_revision: Revision::try_new(3).expect("revision"),
                },
            )
            .expect("Plan confirmation preview");
        let confirmed = broker
            .commit_plan_confirmation(
                &root,
                &application_id,
                &confirmation_preview.preview_token,
                &confirmation_preview.preview.data.preview_sha256,
                true,
            )
            .expect("Plan confirmation");
        assert_eq!(
            confirmed.data.snapshot.plan.as_ref().expect("Plan").state,
            PlanStateV3::Confirmed
        );

        let draft_preview = broker
            .preview_deliverable_draft(
                &root,
                &application_id,
                ApplicationFlowComposeRequestV3 {
                    expected_revision: Revision::try_new(4).expect("revision"),
                    deliverables: vec![ApplicationFlowDeliverableDraftV3 {
                        kind: item("primary-document"),
                        title: "Private draft".to_owned(),
                        media_type: canisend_contracts::DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3
                            .to_owned(),
                        content: structured_fixture_text("PRIVATE-DRAFT-BODY-V1"),
                    }],
                },
            )
            .expect("draft preview");
        let drafted = broker
            .commit_deliverable_draft(
                &root,
                &application_id,
                &draft_preview.preview_token,
                &draft_preview.preview.data.preview_sha256,
                true,
            )
            .expect("draft commit");
        let deliverable_id = drafted.data.snapshot.deliverables[0].id.clone();
        assert!(Application::audit_deliverables_v4(&root, &application_id, None).is_err());
        let audit = Application::audit_deliverables_v4(
            &root,
            &application_id,
            Some(PrivateReadConsent::granted_by_user()),
        )
        .expect("consented audit");
        assert_eq!(
            audit.data.deliverables[0].content,
            structured_fixture_text("PRIVATE-DRAFT-BODY-V1")
        );

        let revision_preview = broker
            .preview_deliverable_revision(
                &root,
                &application_id,
                ApplicationDeliverableReviseRequestV4 {
                    expected_revision: Revision::try_new(5).expect("revision"),
                    deliverable_id: deliverable_id.clone(),
                    title: "Private revised draft".to_owned(),
                    media_type: canisend_contracts::DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3.to_owned(),
                    content: structured_fixture_text("PRIVATE-DRAFT-BODY-V2"),
                },
            )
            .expect("revision preview");
        let revised = broker
            .commit_deliverable_revision(
                &root,
                &application_id,
                &revision_preview.preview_token,
                &revision_preview.preview.data.preview_sha256,
                true,
            )
            .expect("revision commit");
        assert_eq!(revised.data.snapshot.application.revision.get(), 6);
        assert_eq!(revised.data.snapshot.deliverables[0].id, deliverable_id);
        assert_eq!(revised.data.snapshot.deliverables[0].revision.get(), 2);
        let audit = Application::audit_deliverables_v4(
            &root,
            &application_id,
            Some(PrivateReadConsent::granted_by_user()),
        )
        .expect("revised audit");
        assert_eq!(
            audit.data.deliverables[0].content,
            structured_fixture_text("PRIVATE-DRAFT-BODY-V2")
        );

        assert!(Application::inspect_review_v4(&root, &application_id, None).is_err());
        let read_consent = PrivateReadConsent::granted_by_user();
        let inspected = Application::inspect_review_v4(&root, &application_id, Some(read_consent))
            .expect("review inspect");
        assert_eq!(inspected.operation, "review.inspect");
        assert_eq!(inspected.data.deliverables.len(), 1);

        let disposition_request = ApplicationFlowApproveRequestV3 {
            expected_revision: Revision::try_new(6).expect("revision"),
        };
        assert!(
            broker
                .preview_review_disposition(
                    &root,
                    &application_id,
                    disposition_request.clone(),
                    None,
                )
                .is_err()
        );
        let disposition = broker
            .preview_review_disposition(
                &root,
                &application_id,
                disposition_request,
                Some(read_consent),
            )
            .expect("review disposition preview");
        let approved = broker
            .commit_review_disposition(
                &root,
                &application_id,
                &disposition.preview_token,
                &disposition.preview.data.preview_sha256,
                true,
                Some(read_consent),
            )
            .expect("review disposition commit");
        assert_eq!(approved.data.snapshot.application.revision.get(), 7);

        let destination = format!("applications/{application_id}/exports/agent-v4-test");
        let export_request =
            ApplicationFlowExportRequestV3::try_new(application_id.as_str(), 7, &destination)
                .expect("export request");
        assert!(
            broker
                .preview_export_prepare(&root, &application_id, export_request.clone(), None,)
                .is_err()
        );
        let export_consent = PrivateExportConsent::granted_by_user();
        let export = broker
            .preview_export_prepare(&root, &application_id, export_request, Some(export_consent))
            .expect("export preview");
        let exported = broker
            .commit_export_prepare(
                &root,
                &application_id,
                &export.preview_token,
                &export.preview.data.preview_sha256,
                true,
                Some(export_consent),
            )
            .expect("export commit");
        assert_eq!(exported.operation, "export.prepare.commit");
        assert!(!exported.data.render.submission_performed);
        assert!(
            root.join(&destination)
                .join("render-manifest.json")
                .is_file()
        );
        let listed =
            Application::list_exports_v4(&root, application_id.as_str()).expect("export list");
        assert_eq!(listed.data.exports.len(), 1);
        let shown = Application::show_export_v4(&root, application_id.as_str(), &destination)
            .expect("export show");
        assert_eq!(shown.data.manifest, exported.data.render);
        assert!(
            broker
                .commit_export_prepare(
                    &root,
                    &application_id,
                    &export.preview_token,
                    &export.preview.data.preview_sha256,
                    true,
                    Some(export_consent),
                )
                .is_err()
        );
        let pdf = root.join(shown.data.manifest.documents[0].relative_path.as_str());
        let mut bytes = fs::read(&pdf).expect("exported PDF");
        bytes[0] ^= 1;
        fs::write(&pdf, bytes).expect("tamper exported PDF");
        assert!(Application::show_export_v4(&root, application_id.as_str(), &destination).is_err());

        // Correction after downstream work preserves history and other decisions.
        let before = Application::application_model_v4(&root, application_id.as_str())
            .unwrap()
            .data;
        let original = &before.snapshot.requirements[0];
        let mut request = ApplicationRequirementReviseRequestV4 {
            expected_revision: before.snapshot.application.revision,
            requirement_id: original.id.clone(),
            source: original.source_span.content.clone(),
            requirement: ApplicationFlowRequirementDraftV3 {
                category: original.category.clone(),
                statement: original.statement.clone(),
                priority: original.priority,
                start_byte: original.source_span.start_byte,
                end_byte: original.source_span.end_byte,
            },
        };
        let unchanged = broker
            .preview_requirement_revision(&root, &application_id, request.clone(), None)
            .unwrap();
        assert!(matches!(
            unchanged,
            ApplicationRequirementRevisionPreviewV4::Unchanged { .. }
        ));
        assert!(
            serde_json::to_value(unchanged)
                .unwrap()
                .get("preview_token")
                .is_none()
        );
        request.requirement.priority = RequirementPriorityV3::Recommended;
        let ApplicationRequirementRevisionPreviewV4::Approval(denied) = broker
            .preview_requirement_revision(&root, &application_id, request.clone(), None)
            .unwrap()
        else {
            panic!("changed request needs approval")
        };
        assert!(matches!(
            broker.commit_requirement_revision(
                &root,
                &application_id,
                &denied.preview_token,
                &denied.preview.data.preview_sha256,
                false,
                None
            ),
            Err(ApplicationMutationApprovalErrorV4::Denied)
        ));
        assert!(
            broker
                .commit_requirement_revision(
                    &root,
                    &application_id,
                    &denied.preview_token,
                    &denied.preview.data.preview_sha256,
                    true,
                    None
                )
                .is_err()
        );
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .unwrap()
                .data,
            before
        );
        let ApplicationRequirementRevisionPreviewV4::Approval(preview) = broker
            .preview_requirement_revision(&root, &application_id, request.clone(), None)
            .unwrap()
        else {
            panic!("changed request needs approval")
        };
        let ApplicationRequirementRevisionPreviewV4::Approval(stale) = broker
            .preview_requirement_revision(&root, &application_id, request, None)
            .unwrap()
        else {
            panic!("changed request needs approval")
        };
        assert_eq!(preview.preview.data.changes.len(), 3);
        assert!(
            preview.preview.data.changes[1]
                .contains(before.snapshot.plan.as_ref().unwrap().id.as_str())
        );
        assert!(preview.preview.data.changes[2].contains(deliverable_id.as_str()));
        let after = broker
            .commit_requirement_revision(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                None,
            )
            .unwrap()
            .data;
        assert_eq!(
            after.snapshot.application.revision.get(),
            before.snapshot.application.revision.get() + 1
        );
        let changed = &after.snapshot.requirements[0];
        assert_eq!(changed.id, original.id);
        assert_eq!(changed.revision.get(), original.revision.get() + 1);
        assert_eq!(
            changed.confirmation,
            canisend_contracts::RequirementConfirmationV3::Proposed
        );
        assert_eq!(changed.confirmed_by, None);
        assert_eq!(changed.confirmed_at, None);
        assert_eq!(
            after.snapshot.requirements[1],
            before.snapshot.requirements[1]
        );
        assert_eq!(
            after.snapshot.plan.as_ref().unwrap().state,
            PlanStateV3::Stale
        );
        assert_eq!(
            after.snapshot.deliverables[0].state,
            canisend_contracts::DeliverableStateV3::Stale
        );
        assert_eq!(
            after.snapshot.deliverables[0].content,
            before.snapshot.deliverables[0].content
        );
        assert!(
            broker
                .commit_requirement_revision(
                    &root,
                    &application_id,
                    &preview.preview_token,
                    &preview.preview.data.preview_sha256,
                    true,
                    None
                )
                .is_err()
        );
        assert!(
            broker
                .commit_requirement_revision(
                    &root,
                    &application_id,
                    &stale.preview_token,
                    &stale.preview.data.preview_sha256,
                    true,
                    None
                )
                .is_err()
        );
        let mut workspace = open_workspace_v4(&root).unwrap();
        let history = canisend_store::ApplicationModelRepository::new(&mut workspace.database)
            .history(&application_id)
            .unwrap();
        drop(workspace);
        assert!(
            history
                .iter()
                .any(|entry| entry.snapshot_sha256 == before.snapshot_sha256)
        );
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .unwrap()
                .data,
            after
        );

        let plan_request = |expected_revision| ApplicationPlanProposeRequestV4 {
            expected_revision,
            decision: item("proceed"),
            deliverables: vec![ApplicationFlowPlannedDeliverableV3 {
                kind: item("primary-document"),
                disposition: PlannedDeliverableDispositionV3::Required,
                rationale: "Reconsidered against corrected Requirements".to_owned(),
                constraints: vec!["Use the corrected criterion".to_owned()],
                execution_mode: Some(ExecutionMode::HostAgent),
            }],
        };
        assert!(
            broker
                .preview_plan_proposal(
                    &root,
                    &application_id,
                    plan_request(after.snapshot.application.revision)
                )
                .is_err()
        );
        let decisions = ApplicationRequirementConfirmRequestV4 {
            expected_revision: after.snapshot.application.revision,
            decisions: BTreeMap::from([(
                changed.id.clone(),
                canisend_store::RequirementDecisionV4::Confirm,
            )]),
        };
        let mut overwrite = decisions.clone();
        overwrite.decisions.insert(
            after.snapshot.requirements[1].id.clone(),
            canisend_store::RequirementDecisionV4::Exclude,
        );
        assert!(
            broker
                .preview_requirement_confirmation(&root, &application_id, overwrite)
                .is_err()
        );
        let mut missing = decisions.clone();
        missing.decisions.clear();
        assert!(
            broker
                .preview_requirement_confirmation(&root, &application_id, missing)
                .is_err()
        );
        let denied = broker
            .preview_requirement_confirmation(&root, &application_id, decisions.clone())
            .unwrap();
        assert!(matches!(
            broker.commit_requirement_confirmation(
                &root,
                &application_id,
                &denied.preview_token,
                &denied.preview.data.preview_sha256,
                false
            ),
            Err(ApplicationMutationApprovalErrorV4::Denied)
        ));
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .unwrap()
                .data,
            after
        );
        let preview = broker
            .preview_requirement_confirmation(&root, &application_id, decisions)
            .unwrap();
        let confirmed = broker
            .commit_requirement_confirmation(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
            )
            .unwrap()
            .data;
        assert_eq!(
            confirmed.snapshot.requirements[1],
            after.snapshot.requirements[1]
        );
        assert_eq!(confirmed.snapshot.plan, after.snapshot.plan);
        assert_eq!(confirmed.snapshot.deliverables, after.snapshot.deliverables);

        let mut unsupported = plan_request(confirmed.snapshot.application.revision);
        let mut extra = unsupported.deliverables[0].clone();
        extra.kind = item("supporting-document");
        extra.disposition = PlannedDeliverableDispositionV3::Optional;
        unsupported.deliverables.push(extra);
        let error = broker
            .preview_plan_proposal(&root, &application_id, unsupported)
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("materialized Deliverable kinds or counts is not supported")
        );
        let preview = broker
            .preview_plan_proposal(
                &root,
                &application_id,
                plan_request(confirmed.snapshot.application.revision),
            )
            .unwrap();
        assert!(preview.preview.data.changes[0].contains("Rebuild stale Plan"));
        let reproposed = broker
            .commit_plan_proposal(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
            )
            .unwrap()
            .data;
        assert_eq!(
            reproposed.snapshot.plan.as_ref().unwrap().id,
            confirmed.snapshot.plan.as_ref().unwrap().id
        );
        assert_eq!(
            reproposed.snapshot.plan.as_ref().unwrap().state,
            PlanStateV3::Draft
        );
        assert_eq!(reproposed.snapshot.plan.as_ref().unwrap().decided_by, None);
        assert_eq!(
            reproposed.snapshot.deliverables,
            confirmed.snapshot.deliverables
        );
        let preview = broker
            .preview_plan_confirmation(
                &root,
                &application_id,
                ApplicationPlanConfirmRequestV4 {
                    expected_revision: reproposed.snapshot.application.revision,
                },
            )
            .unwrap();
        let replanned = broker
            .commit_plan_confirmation(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
            )
            .unwrap()
            .data;
        assert_eq!(
            replanned.snapshot.deliverables,
            confirmed.snapshot.deliverables
        );
        assert!(
            broker
                .preview_review_disposition(
                    &root,
                    &application_id,
                    ApplicationFlowApproveRequestV3 {
                        expected_revision: replanned.snapshot.application.revision
                    },
                    Some(read_consent)
                )
                .is_err()
        );
        let recovered_destination = format!("applications/{application_id}/exports/recovered");
        assert!(
            broker
                .preview_export_prepare(
                    &root,
                    &application_id,
                    ApplicationFlowExportRequestV3::try_new(
                        application_id.as_str(),
                        replanned.snapshot.application.revision.get(),
                        &recovered_destination
                    )
                    .unwrap(),
                    Some(export_consent)
                )
                .is_err()
        );
        let preview = broker
            .preview_deliverable_revision(
                &root,
                &application_id,
                ApplicationDeliverableReviseRequestV4 {
                    expected_revision: replanned.snapshot.application.revision,
                    deliverable_id: deliverable_id.clone(),
                    title: "Recovered draft".to_owned(),
                    media_type: canisend_contracts::DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3.to_owned(),
                    content: structured_fixture_text("CORRECTED-DRAFT-BODY"),
                },
            )
            .unwrap();
        let regenerated = broker
            .commit_deliverable_revision(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
            )
            .unwrap()
            .data;
        assert_eq!(regenerated.snapshot.deliverables[0].id, deliverable_id);
        assert_eq!(
            regenerated.snapshot.deliverables[0].plan.revision,
            replanned.snapshot.plan.as_ref().unwrap().revision
        );
        let preview = broker
            .preview_review_disposition(
                &root,
                &application_id,
                ApplicationFlowApproveRequestV3 {
                    expected_revision: regenerated.snapshot.application.revision,
                },
                Some(read_consent),
            )
            .unwrap();
        let reviewed = broker
            .commit_review_disposition(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                Some(read_consent),
            )
            .unwrap()
            .data;
        let preview = broker
            .preview_export_prepare(
                &root,
                &application_id,
                ApplicationFlowExportRequestV3::try_new(
                    application_id.as_str(),
                    reviewed.snapshot.application.revision.get(),
                    &recovered_destination,
                )
                .unwrap(),
                Some(export_consent),
            )
            .unwrap();
        let exported = broker
            .commit_export_prepare(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
                Some(export_consent),
            )
            .unwrap();
        assert_eq!(
            exported.data.render.snapshot_sha256,
            reviewed.snapshot_sha256
        );
        assert!(
            root.join(recovered_destination)
                .join("render-manifest.json")
                .is_file()
        );
        let mut workspace = open_workspace_v4(&root).unwrap();
        let history = canisend_store::ApplicationModelRepository::new(&mut workspace.database)
            .history(&application_id)
            .unwrap();
        drop(workspace);
        assert!(
            history
                .iter()
                .any(|entry| entry.snapshot_sha256 == before.snapshot_sha256)
        );

        let old_material = &reviewed.snapshot.deliverables[0];
        let mut source_request = source_revision_request(&reviewed);
        source_request
            .text
            .push_str("\nUpdated opportunity context.");
        let ApplicationSourceRevisionPreviewV4::Approval(preview) = broker
            .preview_source_revision(&root, &application_id, source_request)
            .unwrap()
        else {
            panic!("approval")
        };
        let changes = preview.preview.data.changes.join("\n");
        assert!(changes.contains(reviewed.snapshot.plan.as_ref().unwrap().id.as_str()));
        assert!(changes.contains(old_material.id.as_str()));
        let revised = broker
            .commit_source_revision(
                &root,
                &application_id,
                &preview.preview_token,
                &preview.preview.data.preview_sha256,
                true,
            )
            .unwrap()
            .data;
        assert_eq!(
            revised.snapshot.plan.as_ref().unwrap().state,
            PlanStateV3::Stale
        );
        assert_eq!(
            revised.snapshot.deliverables[0].state,
            canisend_contracts::DeliverableStateV3::Stale
        );
        assert_eq!(
            revised.snapshot.deliverables[0].content,
            old_material.content
        );
        assert!(
            broker
                .preview_export_prepare(
                    &root,
                    &application_id,
                    ApplicationFlowExportRequestV3::try_new(
                        application_id.as_str(),
                        revised.snapshot.application.revision.get(),
                        &format!("applications/{application_id}/exports/stale-source")
                    )
                    .unwrap(),
                    Some(export_consent)
                )
                .is_err()
        );

        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn template_upgrade_rejects_a_substituted_digest_before_approval() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let stored = create_application(&root, "Exact approval scope");
        let mut context = resource_context(&stored);
        context.pack.content_digest = Sha256Digest::try_new("0".repeat(64)).unwrap();
        assert!(matches!(
            mutation_scope(&root, &stored.snapshot.application.id, &context),
            Err(ApplicationError::ResourceIntegrity(_))
        ));
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn mutation_preview_is_bound_to_the_exact_application() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let first = create_application(&root, "First");
        let second = create_application(&root, "Second");
        let first_id = first.snapshot.application.id;
        let second_id = second.snapshot.application.id;
        let decisions = first
            .snapshot
            .requirements
            .iter()
            .map(|requirement| {
                (
                    requirement.id.clone(),
                    canisend_store::RequirementDecisionV4::Confirm,
                )
            })
            .collect();
        let broker = ApplicationMutationApprovalBrokerV4::default();
        let preview = broker
            .preview_requirement_confirmation(
                &root,
                &first_id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    decisions,
                },
            )
            .expect("preview");
        assert!(
            broker
                .commit_requirement_confirmation(
                    &root,
                    &second_id,
                    &preview.preview_token,
                    &preview.preview.data.preview_sha256,
                    true,
                )
                .is_err()
        );
        assert_eq!(
            Application::application_model_v4(&root, first_id.as_str())
                .expect("first")
                .data
                .snapshot
                .application
                .revision
                .get(),
            1
        );
        assert_eq!(
            Application::application_model_v4(&root, second_id.as_str())
                .expect("second")
                .data
                .snapshot
                .application
                .revision
                .get(),
            1
        );
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn stale_mutation_preview_cannot_overwrite_a_newer_application_revision() {
        let root = root();
        Application::initialize_workspace_v4(&root).expect("Workspace v4");
        let created = create_application(&root, "Stale preview");
        let application_id = created.snapshot.application.id;
        let decisions = created
            .snapshot
            .requirements
            .iter()
            .map(|requirement| {
                (
                    requirement.id.clone(),
                    canisend_store::RequirementDecisionV4::Confirm,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let stale_broker = ApplicationMutationApprovalBrokerV4::default();
        let stale = stale_broker
            .preview_requirement_confirmation(
                &root,
                &application_id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    decisions: decisions.clone(),
                },
            )
            .expect("stale preview");
        let current_broker = ApplicationMutationApprovalBrokerV4::default();
        let current = current_broker
            .preview_requirement_confirmation(
                &root,
                &application_id,
                ApplicationRequirementConfirmRequestV4 {
                    expected_revision: Revision::try_new(1).expect("revision"),
                    decisions,
                },
            )
            .expect("current preview");
        current_broker
            .commit_requirement_confirmation(
                &root,
                &application_id,
                &current.preview_token,
                &current.preview.data.preview_sha256,
                true,
            )
            .expect("current commit");

        assert!(
            stale_broker
                .commit_requirement_confirmation(
                    &root,
                    &application_id,
                    &stale.preview_token,
                    &stale.preview.data.preview_sha256,
                    true,
                )
                .is_err()
        );
        assert_eq!(
            Application::application_model_v4(&root, application_id.as_str())
                .expect("Application")
                .data
                .snapshot
                .application
                .revision
                .get(),
            2
        );
        fs::remove_dir_all(root).expect("remove fixture");
    }
}
