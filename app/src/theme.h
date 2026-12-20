// Estilo del documento a partir de la paleta del sistema.
#pragma once

#include <QColor>
#include <QString>

#include <array>

class QPalette;

namespace theme {

// Colores de los títulos, de h1 a h6: giran el tono del color de acento y
// siempre contrastan con el fondo
std::array<QColor, 6> headingColors(const QPalette &palette);

// Aspecto redondeado de la ventana: pestañas, panel, tarjeta y barras
QString windowStyleSheet(const QPalette &palette);

// Fondo de los bloques de código, que dibuja DocumentView
QColor codeBackground(const QPalette &palette);

// Fondo de las coincidencias de una búsqueda; la actual usa el color de selección
QColor matchBackground(const QPalette &palette);

// Hoja de estilo para las clases que genera render.rs
QString documentStyleSheet(const QPalette &palette);

} // namespace theme
