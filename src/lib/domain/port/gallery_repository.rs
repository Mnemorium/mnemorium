//! The `GalleryRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{Gallery, GalleryItem, GalleryItemMedia};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GalleryFilter {
    pub id: Option<NumericID>,
    pub is_public: Option<bool>,
    pub name: Option<String>,
    pub user_id: Option<NumericID>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GalleryItemFilter {
    pub gallery_id: Option<NumericID>,
    pub item_id: Option<NumericID>,
    pub media: Option<GalleryItemMedia>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GalleryRepository: Send + Sync {
    fn count_items_by_gallery(
        &mut self,
        gallery_ids: &[NumericID],
    ) -> impl Future<Output = Result<Vec<(NumericID, u64)>, RepositoryError>> + Send;

    fn create(
        &mut self,
        gallery: Gallery,
    ) -> impl Future<Output = Result<Gallery, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &GalleryFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn delete_item(
        &mut self,
        filter: &GalleryItemFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(
        &mut self,
        gallery: Gallery,
    ) -> impl Future<Output = Result<Gallery, RepositoryError>> + Send;

    fn save_item(
        &mut self,
        item: GalleryItem,
    ) -> impl Future<Output = Result<GalleryItem, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &GalleryFilter,
    ) -> impl Future<Output = Result<Vec<Gallery>, RepositoryError>> + Send;

    fn search_items(
        &mut self,
        filter: &GalleryItemFilter,
    ) -> impl Future<Output = Result<Vec<GalleryItemDetail>, RepositoryError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GalleryItemDetail {
    file_id: NumericID,
    item: GalleryItem,
    name: String,
}

impl GalleryItemDetail {
    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn item(&self) -> &GalleryItem {
        &self.item
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(item: GalleryItem, file_id: NumericID, name: String) -> Self {
        Self {
            file_id,
            item,
            name,
        }
    }
}

#[cfg(test)]
impl<T: GalleryRepository + ?Sized> GalleryRepository for &mut T {
    fn count_items_by_gallery(
        &mut self,
        gallery_ids: &[NumericID],
    ) -> impl Future<Output = Result<Vec<(NumericID, u64)>, RepositoryError>> + Send {
        (**self).count_items_by_gallery(gallery_ids)
    }

    fn create(
        &mut self,
        gallery: Gallery,
    ) -> impl Future<Output = Result<Gallery, RepositoryError>> + Send {
        (**self).create(gallery)
    }

    fn delete(
        &mut self,
        filter: &GalleryFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn delete_item(
        &mut self,
        filter: &GalleryItemFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete_item(filter)
    }

    fn save(
        &mut self,
        gallery: Gallery,
    ) -> impl Future<Output = Result<Gallery, RepositoryError>> + Send {
        (**self).save(gallery)
    }

    fn save_item(
        &mut self,
        item: GalleryItem,
    ) -> impl Future<Output = Result<GalleryItem, RepositoryError>> + Send {
        (**self).save_item(item)
    }

    fn search(
        &mut self,
        filter: &GalleryFilter,
    ) -> impl Future<Output = Result<Vec<Gallery>, RepositoryError>> + Send {
        (**self).search(filter)
    }

    fn search_items(
        &mut self,
        filter: &GalleryItemFilter,
    ) -> impl Future<Output = Result<Vec<GalleryItemDetail>, RepositoryError>> + Send {
        (**self).search_items(filter)
    }
}
