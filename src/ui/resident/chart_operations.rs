// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sealing a second-edition natal reading from a shared birth revision.

use super::*;
use crate::civil_time::{CIVIL_TIME_BASIS_FACET, RememberedBasis};
use crate::natal_v2::{NatalDraft, NatalReadingV2};

impl ResidentConsultation {
    pub(super) async fn create_natal_v2(
        &mut self,
        action: ConsultationAction,
    ) -> Result<WorkerUpdate, String> {
        let ConsultationAction::CreateNatalV2 {
            resource,
            question,
            basis,
            fold,
            settings,
            orientation,
        } = action
        else {
            return Err("Unsupported chart action".into());
        };
        let client = self
            .personal
            .as_mut()
            .ok_or("Shared birth facts are not open")?;
        let catalog = client.catalog().await?;
        let birth = catalog
            .births
            .iter()
            .find(|b| b.resource == resource)
            .ok_or(
                "Selected birth revision is no longer available from the admitted shared domain",
            )?
            .clone();
        let subject_label = catalog
            .subjects
            .iter()
            .find(|s| s.subject == birth.facts.subject)
            .ok_or("Subject is unavailable")?
            .label
            .clone();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(err)?
            .as_millis() as u64;
        let sealed = NatalReadingV2::seal(NatalDraft {
            persona: catalog.persona,
            subject_label,
            birth,
            question,
            time_basis: basis.clone(),
            fold,
            settings,
            orientation,
            created_at_ms: now,
            nonce: natal_nonce(),
        });
        // A refused input is the form's to fix: keep the shared facts open.
        let reading = match sealed {
            Ok(reading) => reading,
            Err(message) => {
                return Ok(WorkerUpdate::Error {
                    catalog: None,
                    message,
                });
            },
        };
        self.refresh().await?;
        let (mut candidate, edits) = self.candidate()?;
        let host = candidate.host_mut_candidate();
        host.insert_natal_v2(&reading).map_err(err)?;
        host.remember_basis(&RememberedBasis {
            schema: CIVIL_TIME_BASIS_FACET.into(),
            birth_revision: reading.birth.resource.revision.clone(),
            basis,
            fold,
            saved_at_ms: now,
        })
        .map_err(err)?;
        self.commit(edits).await?;
        self.refresh().await?;
        let link = dramatis::resources::SubjectResourceAssociation::about(
            reading.birth.facts.subject.clone(),
            dramatis::resources::ResourceRef {
                domain: "divination".into(),
                id: reading.address(),
                revision: reading.id.clone(),
            },
        );
        if let Some(client) = self.personal.as_mut()
            && let Err(error) = client.associate(&link).await
        {
            self.saved_notice = Some(format!(
                "Natal reading saved; shared subject link could not be saved: {error}"
            ));
        }
        Ok(WorkerUpdate::Catalog(
            self.consultation()?.catalog().map_err(err)?,
        ))
    }
}
