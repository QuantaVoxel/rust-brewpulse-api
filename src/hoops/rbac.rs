use salvo::http::StatusError;
use salvo::jwt_auth::JwtAuthDepotExt;
use salvo::prelude::*;

use crate::dtos::auth::UserRole;
use crate::hoops::jwt::JwtClaims;
use crate::AppResult;

#[derive(Clone, Debug)]
pub struct RoleGuard {
    allowed: Vec<UserRole>,
}

pub fn require_roles(roles: &[UserRole]) -> RoleGuard {
    RoleGuard {
        allowed: roles.to_vec(),
    }
}

pub fn require_admin() -> RoleGuard {
    require_roles(&[UserRole::Admin])
}

pub fn current_claims(depot: &Depot) -> AppResult<&JwtClaims> {
    depot
        .jwt_auth_data::<JwtClaims>()
        .map(|data| &data.claims)
        .ok_or_else(|| StatusError::unauthorized().brief("Authentication required").into())
}

#[async_trait]
impl Handler for RoleGuard {
    async fn handle(
        &self,
        _req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        let Some(data) = depot.jwt_auth_data::<JwtClaims>() else {
            res.render(StatusError::unauthorized().brief("Authentication required"));
            ctrl.skip_rest();
            return;
        };

        if !self.allowed.contains(&data.claims.role) {
            res.render(StatusError::forbidden().brief("Insufficient permissions"));
            ctrl.skip_rest();
        }
    }
}
