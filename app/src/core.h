// Acceso a la lógica en Rust con tipos de Qt.
#pragma once

#include <QString>

#include <expected>

namespace core {

// HTML del documento o el mensaje de error para mostrar
std::expected<QString, QString> loadHtml(const QString &path);

} // namespace core
