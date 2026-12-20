// Acceso a la lógica en Rust con tipos de Qt.
#pragma once

#include <QString>

#include <expected>

namespace core {

// HTML del documento o el mensaje de error para mostrar
std::expected<QString, QString> loadHtml(const QString &path);

// Marca o desmarca una tarea en el archivo y devuelve el HTML actualizado.
// Si el archivo ya no corresponde a shownHtml, no lo modifica
std::expected<QString, QString> toggleTask(const QString &path, const QString &shownHtml, int task);

} // namespace core
