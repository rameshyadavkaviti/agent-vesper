use crate::live_quotes::AssetInput;
use crate::market::StellarAsset;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct TriangularPath {
    pub asset_a: AssetInput,
    pub asset_b: AssetInput,
    pub path_id: String,
}

pub struct DiscoveryLimits;

impl DiscoveryLimits {
    pub const MAX_ASSETS: usize = 100;
    pub const MAX_PATHS: usize = 50;
}

fn authorized_accounts(asset: &StellarAsset) -> u64 {
    asset
        .accounts
        .get("authorized")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

pub fn rank_assets(mut assets: Vec<StellarAsset>) -> Vec<AssetInput> {
    assets.retain(|asset| {
        !asset.asset_code.is_empty()
            && !asset.asset_issuer.is_empty()
            && asset.asset_type.starts_with("credit_")
            && asset.asset_code != "USDC"
    });
    assets.sort_by(|a, b| {
        authorized_accounts(b)
            .cmp(&authorized_accounts(a))
            .then_with(|| b.num_liquidity_pools.cmp(&a.num_liquidity_pools))
            .then_with(|| a.asset_code.cmp(&b.asset_code))
            .then_with(|| a.asset_issuer.cmp(&b.asset_issuer))
    });
    let mut seen = std::collections::HashSet::new();
    let mut ranked = assets
        .into_iter()
        .filter_map(|asset| {
            let key = format!("{}:{}", asset.asset_code, asset.asset_issuer);
            if !seen.insert(key) {
                return None;
            }
            Some(AssetInput {
                code: Some(asset.asset_code),
                issuer: Some(asset.asset_issuer),
            })
        })
        .collect::<Vec<_>>();
    // Native XLM is not returned by Horizon's credit-asset catalogue, but it is
    // a core Stellar DEX asset and must participate in triangular path discovery.
    ranked.insert(
        0,
        AssetInput {
            code: None,
            issuer: None,
        },
    );
    ranked
}

pub fn generate_paths(assets: &[AssetInput], max_paths: usize) -> Vec<TriangularPath> {
    let mut paths = Vec::new();
    let limit = max_paths.min(DiscoveryLimits::MAX_PATHS);
    for i in 0..assets.len() {
        for j in (i + 1)..assets.len() {
            let a = &assets[i];
            let b = &assets[j];
            let label = |asset: &AssetInput| {
                format!(
                    "{}:{}",
                    asset.code.as_deref().unwrap_or("XLM"),
                    asset.issuer.as_deref().unwrap_or("native")
                )
            };
            let a_label = label(a);
            let b_label = label(b);
            paths.push(TriangularPath {
                asset_a: a.clone(),
                asset_b: b.clone(),
                path_id: format!("USDC>{a_label}>{b_label}>USDC"),
            });
            if paths.len() >= limit {
                return paths;
            }
            paths.push(TriangularPath {
                asset_a: b.clone(),
                asset_b: a.clone(),
                path_id: format!("USDC>{b_label}>{a_label}>USDC"),
            });
            if paths.len() >= limit {
                return paths;
            }
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(code: &str, issuer: &str) -> StellarAsset {
        StellarAsset {
            asset_type: "credit_alphanum4".into(),
            asset_code: code.into(),
            asset_issuer: issuer.into(),
            paging_token: format!("{code}-{issuer}"),
            num_claimable_balances: 0,
            num_contracts: 0,
            num_liquidity_pools: 0,
            claimable_balances_amount: None,
            contracts_amount: None,
            liquidity_pools_amount: None,
            accounts: serde_json::json!({"authorized":10}),
            balances: serde_json::Value::Null,
            flags: serde_json::Value::Null,
        }
    }

    #[test]
    fn ranking_deduplicates_by_code_and_issuer_and_excludes_usdc() {
        let items = rank_assets(vec![
            asset("AAA", "G111"),
            asset("AAA", "G111"),
            asset("AAA", "G222"),
            asset("USDC", "G333"),
        ]);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].code, None);
        assert_eq!(items[1].issuer.as_deref(), Some("G111"));
    }

    #[test]
    fn paths_are_directed_and_never_repeat_the_same_asset() {
        let assets = vec![
            AssetInput {
                code: Some("AAA".into()),
                issuer: Some("G111".into()),
            },
            AssetInput {
                code: Some("BBB".into()),
                issuer: Some("G222".into()),
            },
            AssetInput {
                code: Some("CCC".into()),
                issuer: Some("G333".into()),
            },
        ];
        let paths = generate_paths(&assets, 50);
        assert_eq!(paths.len(), 6);
        assert_ne!(paths[0].path_id, paths[1].path_id);
        assert!(paths.iter().all(|p| p.asset_a.code != p.asset_b.code));
    }

    #[test]
    fn path_limit_is_enforced() {
        let assets = (0..10)
            .map(|i| AssetInput {
                code: Some(format!("A{i}")),
                issuer: Some(format!("G{i}")),
            })
            .collect::<Vec<_>>();
        assert_eq!(generate_paths(&assets, 3).len(), 3);
    }
}
