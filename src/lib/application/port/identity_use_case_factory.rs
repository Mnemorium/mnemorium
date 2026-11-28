//! The `Identity` use-case factory port.

use std::sync::Arc;

use crate::application::port::{
    GetPermissionSummaryUseCase, GetResourcePermissionUseCase, LoginUserUseCase,
    PatchCredentialUseCase, PutResourcePermissionUseCase, RegenerateTokenUseCase,
    RegisterUserUseCase, RevokeShareUseCase, SetupRootAdminUseCase, ShareResourceUseCase,
};

#[cfg_attr(test, mockall::automock)]
pub(crate) trait IdentityUseCaseFactory: Send + Sync {
    fn get_permission_summary(&self) -> Arc<dyn GetPermissionSummaryUseCase>;

    fn get_resource_permission(&self) -> Arc<dyn GetResourcePermissionUseCase>;

    fn login_user(&self) -> Arc<dyn LoginUserUseCase>;

    fn patch_credential(&self) -> Arc<dyn PatchCredentialUseCase>;

    fn put_resource_permission(&self) -> Arc<dyn PutResourcePermissionUseCase>;

    fn regenerate_token(&self) -> Arc<dyn RegenerateTokenUseCase>;

    fn register_user(&self) -> Arc<dyn RegisterUserUseCase>;

    fn revoke_share(&self) -> Arc<dyn RevokeShareUseCase>;

    fn setup_root_admin(&self) -> Arc<dyn SetupRootAdminUseCase>;

    fn share_resource(&self) -> Arc<dyn ShareResourceUseCase>;
}
