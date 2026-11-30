use salvo::prelude::*;

use crate::handlers::v1::assets::equipment_types as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("equipment-types")
        .get(h::list_equipment_types)
        .push(
            Router::new()
                .hoop(hoops::require_admin())
                .post(h::create_equipment_type),
        )
        .push(
            Router::with_path("{id}")
                .get(h::get_equipment_type)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_equipment_type)
                        .delete(h::delete_equipment_type),
                )
                .push(Router::with_path("equipment").get(h::list_equipment_type_equipment)),
        )
}
