#include "core.h"
#include "mainwindow.h"

#include <QApplication>
#include <QCommandLineParser>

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
    parser.addPositionalArgument(QStringLiteral("archivo"),
                                 QStringLiteral("Archivo Markdown que se abre"));
    parser.process(app);

    const QStringList arguments = parser.positionalArguments();
    if (arguments.size() != 1) {
        std::fputs("Uso: tirion archivo.md\n", stderr);
        return 2;
    }

    const QString &path = arguments.first();
    const auto html = core::loadHtml(path);
    if (!html) {
        std::fprintf(stderr, "tirion: %s: %s\n", qUtf8Printable(path), qUtf8Printable(html.error()));
        return EXIT_FAILURE;
    }

    MainWindow window;
    window.showDocument(path, *html);
    window.show();
    return QApplication::exec();
}
