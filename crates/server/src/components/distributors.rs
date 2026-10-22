//! Availability is optional, time-sensitive retrieved data; manufacturer research never needs a distributor key.
use async_trait::async_trait;
use pcb_domain::components::DistributorOffer;
#[async_trait]
pub trait DistributorProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn offers(
        &self,
        manufacturer: &str,
        exact_mpn: &str,
    ) -> Result<Vec<DistributorOffer>, String>;
}
pub struct UnconfiguredDistributor;
#[async_trait]
impl DistributorProvider for UnconfiguredDistributor {
    fn name(&self) -> &str {
        "NOT_CONFIGURED"
    }
    async fn offers(&self, _: &str, _: &str) -> Result<Vec<DistributorOffer>, String> {
        Ok(vec![])
    }
}
