//! The `AssetUnitOfWork` port.

use crate::domain::port::{FileRepository, MimeTypeRepository, UnitOfWork, UploadRepository};

pub(crate) trait AssetUnitOfWork: UnitOfWork {
    fn files(&mut self) -> impl FileRepository + '_;

    fn mime_types(&mut self) -> impl MimeTypeRepository + '_;

    fn uploads(&mut self) -> impl UploadRepository + '_;
}
