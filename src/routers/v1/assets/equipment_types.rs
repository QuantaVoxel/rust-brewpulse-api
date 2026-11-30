use salvo::prelude::*;

use crate::handlers::v1::assets::equipment_types as h;

pub fn router() -> Router {
    Router::with_path("equipment-types")
        .get(h::list_equipment_types)
        .post(h::create_equipment_type)
        .push(
            Router::with_path("{id}")
                .get(h::get_equipment_type)
                .patch(h::update_equipment_type)
                .delete(h::delete_equipment_type)
                .push(Router::with_path("equipment").get(h::list_equipment_type_equipment)),
        )
}
