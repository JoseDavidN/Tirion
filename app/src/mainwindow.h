// Ventana del visor: panel lateral y pestañas.
#pragma once

#include <QMainWindow>

#include <expected>

namespace core {
class Watcher;
}
class DocumentView;
class QAction;
class QLabel;
class QSplitter;
class QStackedWidget;
class QTabBar;
class SearchBar;
class Sidebar;

class MainWindow : public QMainWindow
{
    Q_OBJECT

public:
    enum class OpenIn { CurrentTab, NewTab };

    explicit MainWindow(QWidget *parent = nullptr);

    // Si el documento ya está abierto, cambia a su pestaña.
    // Si falla, devuelve el mensaje de error y no cambia nada
    std::expected<void, QString> openDocument(const QString &path, OpenIn target);
    void openFolder(const QString &path);

protected:
    void changeEvent(QEvent *event) override;

private:
    QWidget *createDocumentArea();
    DocumentView *addTab();
    void toggleTask(DocumentView *view, int task);
    void reloadDocuments();
    void openLink(DocumentView *view, const QUrl &url, bool newTab);
    void zoom(int steps);
    void search();
    void stepSearch(int step);
    void updateSearchResult();
    void watch(const QString &path);
    DocumentView *currentView() const;
    DocumentView *viewAt(int tab) const;
    int tabOf(const DocumentView *view) const;
    void closeTab(int tab);
    void switchTab(int step);
    void updateCurrentDocument();
    void setSidebarVisible(bool visible);
    void createSidebar(const QString &folder);

    QSplitter *m_splitter;
    QTabBar *m_tabs;             // cada pestaña guarda su vista en tabData
    QStackedWidget *m_documents; // la primera página es el mensaje de ventana vacía
    QAction *m_toggleSidebar;
    QLabel *m_notice; // aviso sobre el documento actual
    SearchBar *m_searchBar;
    core::Watcher *m_watcher;
    int m_zoom = 100; // porcentaje, común a todas las pestañas
    Sidebar *m_sidebar = nullptr; // se crea al mostrarlo por primera vez
};
