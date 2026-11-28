//! The `Asset` use-case factory port.

use std::sync::Arc;

use crate::application::port::{
    BeginUploadUseCase, CancelUploadUseCase, CompleteUploadUseCase, GetAssetContentUseCase,
    GetAudioUseCase, GetFileUseCase, GetImageUseCase, GetUploadUseCase, GetVideoUseCase,
    ListFilesUseCase, ReapUploadsUseCase, WriteUploadChunkUseCase,
};

#[cfg_attr(test, mockall::automock)]
pub(crate) trait AssetUseCaseFactory: Send + Sync {
    fn begin_upload(&self) -> Arc<dyn BeginUploadUseCase>;

    fn cancel_upload(&self) -> Arc<dyn CancelUploadUseCase>;

    fn complete_upload(&self) -> Arc<dyn CompleteUploadUseCase>;

    fn get_asset_content(&self) -> Arc<dyn GetAssetContentUseCase>;

    fn get_audio(&self) -> Arc<dyn GetAudioUseCase>;

    fn get_file(&self) -> Arc<dyn GetFileUseCase>;

    fn get_image(&self) -> Arc<dyn GetImageUseCase>;

    fn get_upload(&self) -> Arc<dyn GetUploadUseCase>;

    fn get_video(&self) -> Arc<dyn GetVideoUseCase>;

    fn list_files(&self) -> Arc<dyn ListFilesUseCase>;

    fn reap_uploads(&self) -> Arc<dyn ReapUploadsUseCase>;

    fn write_upload_chunk(&self) -> Arc<dyn WriteUploadChunkUseCase>;
}
