// Iconos propios de trazo fino. Toman el color de la paleta al dibujarse, así
// que siguen los cambios de tema sin volver a crearlos.
#pragma once

#include <QIcon>

namespace icons {

enum class Shape {
    Panel, // activado: panel visible
    Document,
    Folder, // activado: carpeta desplegada
    Close,
    Up,
    Down,
};

QIcon get(Shape shape);

} // namespace icons
