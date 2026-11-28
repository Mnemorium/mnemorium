//! The `Identity` use-case factory.

use std::sync::Arc;

use crate::application::port::{
    GetPermissionSummaryUseCase, GetResourcePermissionUseCase, IdentityUseCaseFactory,
    LoginUserUseCase, PatchCredentialUseCase, PutResourcePermissionUseCase, RegenerateTokenUseCase,
    RegisterUserUseCase, RevokeShareUseCase, SetupRootAdminUseCase, ShareResourceUseCase,
};
use crate::application::use_case::{
    GetPermissionSummary, GetResourcePermission, LoginUser, PatchCredential, PutResourcePermission,
    RegenerateToken, RegisterUser, RevokeShare, SetupRootAdmin, ShareResource,
};
use crate::domain::model::{Configuration, InstanceState};
use crate::infrastructure::outbound::argon2::Argon2PasswordHasher;
use crate::infrastructure::outbound::jwt::JwtTokenProvider;
use crate::infrastructure::outbound::sqlx::SqlxUnitOfWorkFactory;
use crate::infrastructure::outbound::{
    KeyedLoginAttemptLimiter, LoginAttemptLimit, SetupAttemptLimit,
};

pub(crate) struct RuntimeIdentityUseCaseFactory {
    configuration: Arc<Configuration>,
    instance_state: Arc<InstanceState>,
    login_attempt_limit: Arc<LoginAttemptLimit>,
    setup_attempt_limit: Arc<SetupAttemptLimit>,
    unit_of_work_factory: Arc<SqlxUnitOfWorkFactory>,
}

impl RuntimeIdentityUseCaseFactory {
    #[must_use]
    pub(crate) fn new(
        configuration: Arc<Configuration>,
        instance_state: Arc<InstanceState>,
        login_attempt_limit: Arc<LoginAttemptLimit>,
        setup_attempt_limit: Arc<SetupAttemptLimit>,
        unit_of_work_factory: Arc<SqlxUnitOfWorkFactory>,
    ) -> Self {
        Self {
            configuration,
            instance_state,
            login_attempt_limit,
            setup_attempt_limit,
            unit_of_work_factory,
        }
    }

    fn password_hasher(&self) -> Arc<Argon2PasswordHasher> {
        Arc::new(Argon2PasswordHasher::new(
            self.instance_state.pepper().as_bytes().to_vec(),
        ))
    }

    fn token_provider(&self) -> Arc<JwtTokenProvider> {
        Arc::new(JwtTokenProvider::new(
            self.instance_state.jwt_secret().to_owned(),
            self.configuration.security().jwt().ttl(),
        ))
    }
}

impl IdentityUseCaseFactory for RuntimeIdentityUseCaseFactory {
    fn get_permission_summary(&self) -> Arc<dyn GetPermissionSummaryUseCase> {
        Arc::new(GetPermissionSummary::new(Arc::clone(
            &self.unit_of_work_factory,
        )))
    }

    fn get_resource_permission(&self) -> Arc<dyn GetResourcePermissionUseCase> {
        Arc::new(GetResourcePermission::new(Arc::clone(
            &self.unit_of_work_factory,
        )))
    }

    fn login_user(&self) -> Arc<dyn LoginUserUseCase> {
        Arc::new(LoginUser::new(
            Arc::clone(&self.unit_of_work_factory),
            self.password_hasher(),
            self.token_provider(),
            Arc::new(KeyedLoginAttemptLimiter::new(Arc::clone(
                &self.login_attempt_limit,
            ))),
        ))
    }

    fn patch_credential(&self) -> Arc<dyn PatchCredentialUseCase> {
        Arc::new(PatchCredential::new(
            Arc::clone(&self.unit_of_work_factory),
            self.password_hasher(),
        ))
    }

    fn put_resource_permission(&self) -> Arc<dyn PutResourcePermissionUseCase> {
        Arc::new(PutResourcePermission::new(Arc::clone(
            &self.unit_of_work_factory,
        )))
    }

    fn regenerate_token(&self) -> Arc<dyn RegenerateTokenUseCase> {
        Arc::new(RegenerateToken::new(
            Arc::clone(&self.unit_of_work_factory),
            self.token_provider(),
        ))
    }

    fn register_user(&self) -> Arc<dyn RegisterUserUseCase> {
        Arc::new(RegisterUser::new(
            Arc::clone(&self.unit_of_work_factory),
            self.password_hasher(),
        ))
    }

    fn revoke_share(&self) -> Arc<dyn RevokeShareUseCase> {
        Arc::new(RevokeShare::new(Arc::clone(&self.unit_of_work_factory)))
    }

    fn setup_root_admin(&self) -> Arc<dyn SetupRootAdminUseCase> {
        Arc::new(SetupRootAdmin::new(
            Arc::clone(&self.unit_of_work_factory),
            self.password_hasher(),
            Arc::clone(&self.setup_attempt_limit),
            self.instance_state.pepper().to_owned(),
        ))
    }

    fn share_resource(&self) -> Arc<dyn ShareResourceUseCase> {
        Arc::new(ShareResource::new(Arc::clone(&self.unit_of_work_factory)))
    }
}
