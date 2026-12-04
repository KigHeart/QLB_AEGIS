//! Typed inventory of cryptographic assets and their protocol dependencies.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Cryptographic function performed by an inventoried asset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveKind {
    /// Key encapsulation or key establishment.
    KeyEncapsulation,
    /// Digital signature or authentication.
    Signature,
    /// Cryptographic hash.
    Hash,
    /// Key derivation function.
    KeyDerivation,
    /// Hiding or binding commitment.
    Commitment,
    /// Zero-knowledge proof system.
    ProofSystem,
    /// Randomness generation.
    Randomness,
    /// Consensus authentication or certificate construction.
    ConsensusAuthentication,
}

/// Lifecycle status under the project's cryptographic policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleStatus {
    /// Research candidate; not approved for use.
    Candidate,
    /// Reviewed and permitted, but not currently active.
    Approved,
    /// Active in the specified protocol or implementation.
    Active,
    /// Scheduled for replacement.
    Deprecated,
    /// Disallowed by policy.
    Prohibited,
    /// No longer used for new operations.
    Retired,
}

/// Current assessment of an asset's security.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityAssessment {
    /// No assessment has been completed.
    Unassessed,
    /// Assessment is in progress.
    UnderReview,
    /// Evidence supports the intended security properties.
    Accepted,
    /// Assessment found the required properties are not met.
    Rejected,
    /// A relevant vulnerability or compromise is known.
    Compromised,
}

/// Expected retention period for data protected by this asset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataLifetime {
    /// Data is short-lived and has no continuing confidentiality requirement.
    Ephemeral,
    /// Data is expected to remain sensitive for a limited period.
    Bounded,
    /// Data may need protection for many years.
    LongLived,
    /// Retention requirements are not yet known.
    Unknown,
}

/// Stable identifier for an inventory record.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CryptoAssetId(pub String);

/// A single use of cryptography in the QALABASH software or protocol.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CryptoAsset {
    /// Stable inventory identifier.
    pub id: CryptoAssetId,
    /// Algorithm or construction name.
    pub algorithm: String,
    /// Cryptographic function.
    pub primitive: PrimitiveKind,
    /// Exact parameter-set identifier, if applicable.
    pub parameter_set: Option<String>,
    /// Library and implementation version.
    pub implementation: String,
    /// Crate, module, protocol or infrastructure location.
    pub location: String,
    /// Protocol purpose, such as transaction authorization or nullifier derivation.
    pub purpose: String,
    /// Protocol or wire-format version using this asset.
    pub protocol_version: String,
    /// Expected lifetime of the protected data.
    pub data_lifetime: DataLifetime,
    /// Lifecycle status.
    pub lifecycle: LifecycleStatus,
    /// Current security assessment.
    pub assessment: SecurityAssessment,
    /// Evidence references supporting the assessment.
    pub evidence_refs: Vec<String>,
}

/// Errors returned by inventory operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryError {
    /// An identifier is already registered.
    DuplicateId,
    /// A required descriptive field is empty.
    EmptyRequiredField,
}

/// In-memory domain model. Durable persistence is provided by a later runtime crate.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CryptoInventory {
    assets: BTreeMap<CryptoAssetId, CryptoAsset>,
}

impl CryptoInventory {
    /// Create an empty inventory.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new cryptographic asset.
    pub fn register(&mut self, asset: CryptoAsset) -> Result<(), InventoryError> {
        if asset.id.0.trim().is_empty()
            || asset.algorithm.trim().is_empty()
            || asset.implementation.trim().is_empty()
            || asset.location.trim().is_empty()
            || asset.purpose.trim().is_empty()
            || asset.protocol_version.trim().is_empty()
        {
            return Err(InventoryError::EmptyRequiredField);
        }

        if self.assets.contains_key(&asset.id) {
            return Err(InventoryError::DuplicateId);
        }

        self.assets.insert(asset.id.clone(), asset);
        Ok(())
    }

    /// Retrieve an asset by its stable identifier.
    #[must_use]
    pub fn get(&self, id: &CryptoAssetId) -> Option<&CryptoAsset> {
        self.assets.get(id)
    }

    /// Iterate over assets in stable identifier order.
    pub fn iter(&self) -> impl Iterator<Item = &CryptoAsset> {
        self.assets.values()
    }

    /// Number of registered cryptographic assets.
    #[must_use]
    pub fn len(&self) -> usize {
        self.assets.len()
    }

    /// Whether the inventory contains no assets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CryptoAsset, CryptoAssetId, CryptoInventory, DataLifetime, InventoryError, LifecycleStatus,
        PrimitiveKind, SecurityAssessment,
    };

    fn asset(id: &str) -> CryptoAsset {
        CryptoAsset {
            id: CryptoAssetId(id.to_owned()),
            algorithm: "ML-KEM-768".to_owned(),
            primitive: PrimitiveKind::KeyEncapsulation,
            parameter_set: Some("FIPS 203 ML-KEM-768".to_owned()),
            implementation: "implementation-version-pending".to_owned(),
            location: "qlb-node::transport".to_owned(),
            purpose: "validator channel key establishment".to_owned(),
            protocol_version: "QALABASH-1".to_owned(),
            data_lifetime: DataLifetime::Bounded,
            lifecycle: LifecycleStatus::Active,
            assessment: SecurityAssessment::UnderReview,
            evidence_refs: Vec::new(),
        }
    }

    #[test]
    fn inventory_registers_and_retrieves_assets() {
        let mut inventory = CryptoInventory::new();
        let record = asset("validator-kem");

        assert_eq!(inventory.register(record.clone()), Ok(()));
        assert_eq!(inventory.get(&record.id), Some(&record));
        assert_eq!(inventory.len(), 1);
    }

    #[test]
    fn duplicate_identifiers_are_rejected() {
        let mut inventory = CryptoInventory::new();

        assert_eq!(inventory.register(asset("same")), Ok(()));
        assert_eq!(
            inventory.register(asset("same")),
            Err(InventoryError::DuplicateId)
        );
    }

    #[test]
    fn incomplete_records_are_rejected() {
        let mut inventory = CryptoInventory::new();
        let mut record = asset("missing-purpose");
        record.purpose.clear();

        assert_eq!(
            inventory.register(record),
            Err(InventoryError::EmptyRequiredField)
        );
    }
}
