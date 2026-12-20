#include "mainwindow.h"

#include <QApplication>
#include <QCommandLineParser>
#include <QDir>
#include <QFileInfo>

#include <cstdio>
#include <cstdlib>

int main(int argc, char *argv[])
{
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("tirion"));
    QApplication::setApplicationDisplayName(QStringLiteral("Tirion"));
    QApplication::setApplicationVersion(QStringLiteral(TIRION_VERSION));
    QGuiApplication::setDesktopFileName(QStringLiteral("tirion"));

    QCommandLineParser parser;
    parser.setApplicationDescription(QStringLiteral("Visor ligero de Markdown"));
    parser.addHelpOption();
    parser.addVersionOption();
    parser.addPositionalArgument(QStringLiteral("rutas"),
                                 QStringLiteral("Archivos Markdown o una carpeta"),
                                 QStringLiteral("rutas..."));
    parser.process(app);

    // Sin rutas, como al abrirlo desde el lanzador, muestra la carpeta actual
    QStringList paths = parser.positionalArguments();
    if (paths.isEmpty())
        paths.append(QDir::currentPath());

    MainWindow window;
    bool openedAny = false;
    for (const QString &path : paths) {
        if (QFileInfo(path).isDir()) {
            window.openFolder(path);
            openedAny = true;
            continue;
        }
        const auto opened = window.openDocument(path, MainWindow::OpenIn::NewTab);
        if (opened)
            openedAny = true;
        else
            std::fprintf(stderr, "tirion: %s: %s\n", qUtf8Printable(path), qUtf8Printable(opened.error()));
    }
    if (!openedAny)
        return EXIT_FAILURE;

    window.show();
    return QApplication::exec();
}
