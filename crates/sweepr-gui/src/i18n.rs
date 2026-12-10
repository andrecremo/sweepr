//! Tiny, dependency-free localization.
//!
//! Languages: English, Spanish, Portuguese, Chinese, French, German.
//! Static labels go through [`Lang::pick`]; messages with runtime values use a
//! template (`{tokens}`) resolved with `pick` then filled by `.replace`, so each
//! language keeps natural grammar without a `match` arm per string.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    Pt,
    Zh,
    Fr,
    De,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::En, Lang::Es, Lang::Pt, Lang::Zh, Lang::Fr, Lang::De];

    /// The language's own name, for the selector.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::Zh => "中文",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
        }
    }

    /// Choose the variant for this language.
    pub fn pick(
        self,
        en: &'static str,
        es: &'static str,
        pt: &'static str,
        zh: &'static str,
        fr: &'static str,
        de: &'static str,
    ) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Es => es,
            Lang::Pt => pt,
            Lang::Zh => zh,
            Lang::Fr => fr,
            Lang::De => de,
        }
    }

    // ---- static labels --------------------------------------------------

    pub fn subtitle(self) -> &'static str {
        self.pick("Windows maintenance", "Mantenimiento de Windows", "Manutenção do Windows", "Windows 维护", "Maintenance Windows", "Windows-Wartung")
    }
    pub fn light(self) -> &'static str {
        self.pick("Light", "Claro", "Claro", "浅色", "Clair", "Hell")
    }
    pub fn dark(self) -> &'static str {
        self.pick("Dark", "Oscuro", "Escuro", "深色", "Sombre", "Dunkel")
    }
    pub fn modules(self) -> &'static str {
        self.pick("MODULES", "MÓDULOS", "MÓDULOS", "模块", "MODULES", "MODULE")
    }
    pub fn ready(self) -> &'static str {
        self.pick("Ready.", "Listo.", "Pronto.", "就绪。", "Prêt.", "Bereit.")
    }
    pub fn cancelled(self) -> &'static str {
        self.pick("Cancelled.", "Cancelado.", "Cancelado.", "已取消。", "Annulé.", "Abgebrochen.")
    }
    pub fn working(self) -> &'static str {
        self.pick("Working…", "Trabajando…", "Trabalhando…", "处理中…", "Traitement…", "Arbeite…")
    }
    pub fn scan(self) -> &'static str {
        self.pick("Scan", "Escanear", "Escanear", "扫描", "Analyser", "Scannen")
    }
    pub fn scan_now(self) -> &'static str {
        self.pick("Scan now", "Escanear ahora", "Escanear agora", "立即扫描", "Analyser", "Jetzt scannen")
    }
    pub fn clean(self) -> &'static str {
        self.pick("Clean…", "Limpiar…", "Limpar…", "清理…", "Nettoyer…", "Bereinigen…")
    }
    pub fn fix(self) -> &'static str {
        self.pick("Fix…", "Reparar…", "Corrigir…", "修复…", "Corriger…", "Beheben…")
    }
    pub fn erase(self) -> &'static str {
        self.pick("Erase…", "Borrar…", "Apagar…", "清除…", "Effacer…", "Löschen…")
    }
    pub fn refresh(self) -> &'static str {
        self.pick("Refresh", "Actualizar", "Atualizar", "刷新", "Actualiser", "Aktualisieren")
    }
    pub fn uninstall_btn(self) -> &'static str {
        self.pick("Uninstall", "Desinstalar", "Desinstalar", "卸载", "Désinstaller", "Deinstallieren")
    }
    pub fn enable(self) -> &'static str {
        self.pick("Enable", "Habilitar", "Habilitar", "启用", "Activer", "Aktivieren")
    }
    pub fn disable(self) -> &'static str {
        self.pick("Disable", "Deshabilitar", "Desabilitar", "禁用", "Désactiver", "Deaktivieren")
    }
    pub fn enabled(self) -> &'static str {
        self.pick("enabled", "habilitado", "habilitado", "已启用", "activé", "aktiviert")
    }
    pub fn disabled(self) -> &'static str {
        self.pick("disabled", "deshabilitado", "desabilitado", "已禁用", "désactivé", "deaktiviert")
    }
    pub fn filter(self) -> &'static str {
        self.pick("Filter:", "Filtro:", "Filtro:", "筛选：", "Filtre :", "Filter:")
    }
    pub fn confirm(self) -> &'static str {
        self.pick("Confirm", "Confirmar", "Confirmar", "确认", "Confirmer", "Bestätigen")
    }
    pub fn cancel(self) -> &'static str {
        self.pick("Cancel", "Cancelar", "Cancelar", "取消", "Annuler", "Abbrechen")
    }
    pub fn kofi(self) -> &'static str {
        self.pick("Support me on Ko-fi", "Apóyame en Ko-fi", "Apoie-me no Ko-fi", "在 Ko-fi 支持我", "Soutenez-moi sur Ko-fi", "Unterstütze mich auf Ko-fi")
    }
    pub fn health(self) -> &'static str {
        self.pick("System health", "Salud del sistema", "Saúde do sistema", "系统健康度", "État du système", "Systemzustand")
    }
    pub fn run_maintenance(self) -> &'static str {
        self.pick("Run maintenance", "Ejecutar mantenimiento", "Executar manutenção", "执行维护", "Lancer la maintenance", "Wartung ausführen")
    }

    // headings
    pub fn h_dashboard(self) -> &'static str {
        self.pick("One-Click Maintenance", "Mantenimiento de un clic", "Manutenção de um clique", "一键维护", "Maintenance en un clic", "Ein-Klick-Wartung")
    }
    pub fn h_disk(self) -> &'static str {
        self.pick("Disk Cleanup", "Limpieza de disco", "Limpeza de disco", "磁盘清理", "Nettoyage du disque", "Datenträgerbereinigung")
    }
    pub fn h_registry(self) -> &'static str {
        self.pick("Registry Cleaner", "Limpiador de registro", "Limpador de registro", "注册表清理", "Nettoyeur de registre", "Registry-Reiniger")
    }
    pub fn h_startup(self) -> &'static str {
        self.pick("Startup Manager", "Administrador de inicio", "Gerenciador de inicialização", "启动项管理", "Gestionnaire de démarrage", "Autostart-Manager")
    }
    pub fn h_privacy(self) -> &'static str {
        self.pick("Privacy Eraser", "Borrador de privacidad", "Apagador de privacidade", "隐私清除", "Effaceur de confidentialité", "Datenschutz-Radierer")
    }
    pub fn h_uninstall(self) -> &'static str {
        self.pick("Uninstaller", "Desinstalador", "Desinstalador", "卸载程序", "Désinstalleur", "Deinstallationsprogramm")
    }

    pub fn dash_subtitle(self) -> &'static str {
        self.pick(
            "Scan disk, registry and startup health in one pass.",
            "Escanea disco, registro y estado de inicio en una sola pasada.",
            "Escaneie disco, registro e a saúde da inicialização de uma vez.",
            "一次性扫描磁盘、注册表和启动项状况。",
            "Analysez le disque, le registre et le démarrage en une seule passe.",
            "Datenträger, Registry und Autostart in einem Durchgang prüfen.",
        )
    }
    pub fn dash_note(self) -> &'static str {
        self.pick(
            "Clean disk + registry from their tabs. Startup is toggled on the Startup tab.",
            "Limpia disco + registro desde sus pestañas. El inicio se activa en la pestaña Inicio.",
            "Limpe disco + registro nas suas abas. A inicialização é alternada na aba Inicialização.",
            "在各自的标签页清理磁盘和注册表。启动项在“启动”标签页切换。",
            "Nettoyez disque et registre depuis leurs onglets. Le démarrage se gère dans l’onglet Démarrage.",
            "Datenträger und Registry in den jeweiligen Tabs bereinigen. Autostart wird im Autostart-Tab umgeschaltet.",
        )
    }

    // column headers
    pub fn c_category(self) -> &'static str {
        self.pick("Category", "Categoría", "Categoria", "类别", "Catégorie", "Kategorie")
    }
    pub fn c_files(self) -> &'static str {
        self.pick("Files", "Archivos", "Arquivos", "文件", "Fichiers", "Dateien")
    }
    pub fn c_size(self) -> &'static str {
        self.pick("Size", "Tamaño", "Tamanho", "大小", "Taille", "Größe")
    }
    pub fn c_total(self) -> &'static str {
        self.pick("Total", "Total", "Total", "合计", "Total", "Gesamt")
    }
    pub fn c_missing(self) -> &'static str {
        self.pick("Missing target", "Destino faltante", "Destino ausente", "缺失目标", "Cible manquante", "Fehlendes Ziel")
    }
    pub fn c_key(self) -> &'static str {
        self.pick("Key", "Clave", "Chave", "键", "Clé", "Schlüssel")
    }
    pub fn c_name(self) -> &'static str {
        self.pick("Name", "Nombre", "Nome", "名称", "Nom", "Name")
    }
    pub fn c_source(self) -> &'static str {
        self.pick("Source", "Origen", "Origem", "来源", "Source", "Quelle")
    }
    pub fn c_state(self) -> &'static str {
        self.pick("State", "Estado", "Estado", "状态", "État", "Status")
    }
    pub fn c_version(self) -> &'static str {
        self.pick("Version", "Versión", "Versão", "版本", "Version", "Version")
    }
    pub fn c_items(self) -> &'static str {
        self.pick("Items", "Elementos", "Itens", "项目", "Éléments", "Einträge")
    }

    // tiles
    pub fn tile_disk(self) -> &'static str {
        self.pick("Disk", "Disco", "Disco", "磁盘", "Disque", "Datenträger")
    }
    pub fn tile_registry(self) -> &'static str {
        self.pick("Registry", "Registro", "Registro", "注册表", "Registre", "Registry")
    }
    pub fn tile_startup(self) -> &'static str {
        self.pick("Startup", "Inicio", "Inicialização", "启动项", "Démarrage", "Autostart")
    }
    pub fn tile_orphans(self) -> &'static str {
        self.pick("orphaned ref(s)", "ref. huérfanas", "ref. órfãs", "无效引用", "réf. orphelines", "verwaiste Verw.")
    }
    pub fn tile_missing_total(self) -> &'static str {
        self.pick("missing / total", "faltan / total", "ausentes / total", "缺失 / 总计", "manquants / total", "fehlend / gesamt")
    }

    // hints / empty states
    pub fn hint_dash(self) -> &'static str {
        self.pick(
            "No scan yet — press Scan now.",
            "Aún no hay escaneo — pulsa Escanear ahora.",
            "Nenhum escaneamento ainda — toque em Escanear agora.",
            "尚未扫描 — 请点击“立即扫描”。",
            "Aucune analyse — cliquez sur Analyser.",
            "Noch kein Scan — auf „Jetzt scannen“ klicken.",
        )
    }
    pub fn hint_disk(self) -> &'static str {
        self.pick(
            "Press Scan to find removable files.",
            "Pulsa Escanear para encontrar archivos eliminables.",
            "Toque em Escanear para encontrar arquivos removíveis.",
            "点击“扫描”以查找可删除的文件。",
            "Cliquez sur Analyser pour trouver les fichiers supprimables.",
            "Auf „Scannen“ klicken, um entfernbare Dateien zu finden.",
        )
    }
    pub fn hint_registry(self) -> &'static str {
        self.pick(
            "Press Scan to find orphaned references.",
            "Pulsa Escanear para encontrar referencias huérfanas.",
            "Toque em Escanear para encontrar referências órfãs.",
            "点击“扫描”以查找无效引用。",
            "Cliquez sur Analyser pour trouver les références orphelines.",
            "Auf „Scannen“ klicken, um verwaiste Verweise zu finden.",
        )
    }
    pub fn registry_clean(self) -> &'static str {
        self.pick(
            "No orphaned references. ✨",
            "Sin referencias huérfanas. ✨",
            "Nenhuma referência órfã. ✨",
            "没有无效引用。✨",
            "Aucune référence orpheline. ✨",
            "Keine verwaisten Verweise. ✨",
        )
    }
    pub fn hint_startup(self) -> &'static str {
        self.pick(
            "Press Scan to list logon startup entries.",
            "Pulsa Escanear para listar las entradas de inicio.",
            "Toque em Escanear para listar as entradas de inicialização.",
            "点击“扫描”以列出登录启动项。",
            "Cliquez sur Analyser pour lister les entrées de démarrage.",
            "Auf „Scannen“ klicken, um Autostart-Einträge aufzulisten.",
        )
    }
    pub fn hint_privacy(self) -> &'static str {
        self.pick(
            "Press Scan. Passwords, cookies and autofill are never touched.",
            "Pulsa Escanear. Las contraseñas, cookies y autocompletado nunca se tocan.",
            "Toque em Escanear. Senhas, cookies e preenchimento automático nunca são tocados.",
            "点击“扫描”。密码、Cookie 和自动填充绝不会被触碰。",
            "Cliquez sur Analyser. Mots de passe, cookies et saisie automatique ne sont jamais touchés.",
            "Auf „Scannen“ klicken. Passwörter, Cookies und AutoAusfüllen bleiben unberührt.",
        )
    }
    pub fn privacy_note(self) -> &'static str {
        self.pick(
            "Passwords, cookies and autofill are never touched.",
            "Las contraseñas, cookies y autocompletado nunca se tocan.",
            "Senhas, cookies e preenchimento automático nunca são tocados.",
            "密码、Cookie 和自动填充绝不会被触碰。",
            "Mots de passe, cookies et saisie automatique ne sont jamais touchés.",
            "Passwörter, Cookies und AutoAusfüllen bleiben unberührt.",
        )
    }
    pub fn hint_uninstall(self) -> &'static str {
        self.pick(
            "Press Refresh to list installed programs.",
            "Pulsa Actualizar para listar los programas instalados.",
            "Toque em Atualizar para listar os programas instalados.",
            "点击“刷新”以列出已安装的程序。",
            "Cliquez sur Actualiser pour lister les programmes installés.",
            "Auf „Aktualisieren“ klicken, um installierte Programme aufzulisten.",
        )
    }

    // worker "doing…" labels (shown as "{what}…")
    pub fn w_scan_disk(self) -> &'static str {
        self.pick("Scanning disk", "Escaneando disco", "Escaneando disco", "正在扫描磁盘", "Analyse du disque", "Datenträger wird gescannt")
    }
    pub fn w_scan_registry(self) -> &'static str {
        self.pick("Scanning registry", "Escaneando registro", "Escaneando registro", "正在扫描注册表", "Analyse du registre", "Registry wird gescannt")
    }
    pub fn w_read_startup(self) -> &'static str {
        self.pick("Reading startup", "Leyendo inicio", "Lendo inicialização", "正在读取启动项", "Lecture du démarrage", "Autostart wird gelesen")
    }
    pub fn w_scan_privacy(self) -> &'static str {
        self.pick("Scanning privacy traces", "Escaneando rastros de privacidad", "Escaneando rastros de privacidade", "正在扫描隐私痕迹", "Analyse des traces de confidentialité", "Datenschutzspuren werden gescannt")
    }
    pub fn w_read_installed(self) -> &'static str {
        self.pick("Reading installed programs", "Leyendo programas instalados", "Lendo programas instalados", "正在读取已安装的程序", "Lecture des programmes installés", "Installierte Programme werden gelesen")
    }
    pub fn oneclick_scanning(self) -> &'static str {
        self.pick("One-Click scan…", "Escaneo de un clic…", "Escaneamento de um clique…", "一键扫描…", "Analyse en un clic…", "Ein-Klick-Scan…")
    }
    pub fn oneclick_done(self) -> &'static str {
        self.pick("One-Click scan complete.", "Escaneo de un clic completado.", "Escaneamento de um clique concluído.", "一键扫描完成。", "Analyse en un clic terminée.", "Ein-Klick-Scan abgeschlossen.")
    }

    pub fn health_hint(self, score: i32) -> &'static str {
        if score >= 80 {
            self.pick("Looking great.", "Todo en orden.", "Tudo em ordem.", "状态良好。", "Tout va bien.", "Alles bestens.")
        } else if score >= 50 {
            self.pick("Some cleanup recommended.", "Se recomienda limpieza.", "Limpeza recomendada.", "建议进行清理。", "Un nettoyage est conseillé.", "Etwas Bereinigung empfohlen.")
        } else {
            self.pick("Maintenance needed.", "Mantenimiento necesario.", "Manutenção necessária.", "需要进行维护。", "Maintenance nécessaire.", "Wartung erforderlich.")
        }
    }

    // ---- dynamic messages (template + replace) -------------------------

    pub fn st_disk(self, bytes: &str, files: usize) -> String {
        self.pick(
            "Disk: {b} reclaimable in {f} file(s).",
            "Disco: {b} recuperables en {f} archivo(s).",
            "Disco: {b} recuperáveis em {f} arquivo(s).",
            "磁盘：{f} 个文件中可回收 {b}。",
            "Disque : {b} récupérables dans {f} fichier(s).",
            "Datenträger: {b} freigebbar in {f} Datei(en).",
        )
        .replace("{b}", bytes)
        .replace("{f}", &files.to_string())
    }
    pub fn st_registry(self, n: usize) -> String {
        self.pick(
            "Registry: {n} orphaned reference(s).",
            "Registro: {n} referencia(s) huérfana(s).",
            "Registro: {n} referência(s) órfã(s).",
            "注册表：{n} 个无效引用。",
            "Registre : {n} référence(s) orpheline(s).",
            "Registry: {n} verwaiste Verweise.",
        )
        .replace("{n}", &n.to_string())
    }
    pub fn st_startup(self, n: usize) -> String {
        self.pick(
            "Startup: {n} entrie(s).",
            "Inicio: {n} entrada(s).",
            "Inicialização: {n} entrada(s).",
            "启动项：{n} 个条目。",
            "Démarrage : {n} entrée(s).",
            "Autostart: {n} Einträge.",
        )
        .replace("{n}", &n.to_string())
    }
    pub fn st_privacy(self, n: usize, bytes: &str) -> String {
        self.pick(
            "Privacy: {n} trace(s), {b}.",
            "Privacidad: {n} rastro(s), {b}.",
            "Privacidade: {n} rastro(s), {b}.",
            "隐私：{n} 条痕迹，{b}。",
            "Confidentialité : {n} trace(s), {b}.",
            "Datenschutz: {n} Spuren, {b}.",
        )
        .replace("{n}", &n.to_string())
        .replace("{b}", bytes)
    }
    pub fn st_installed(self, n: usize) -> String {
        self.pick(
            "{n} installed program(s).",
            "{n} programa(s) instalado(s).",
            "{n} programa(s) instalado(s).",
            "{n} 个已安装的程序。",
            "{n} programme(s) installé(s).",
            "{n} installierte Programme.",
        )
        .replace("{n}", &n.to_string())
    }
    pub fn st_error(self, e: &str) -> String {
        self.pick("Error: {e}", "Error: {e}", "Erro: {e}", "错误：{e}", "Erreur : {e}", "Fehler: {e}")
            .replace("{e}", e)
    }
    pub fn files_count(self, n: usize) -> String {
        self.pick("{n} file(s)", "{n} archivo(s)", "{n} arquivo(s)", "{n} 个文件", "{n} fichier(s)", "{n} Datei(en)")
            .replace("{n}", &n.to_string())
    }

    pub fn applied_disk(self, ok: usize, bytes: &str) -> String {
        self.pick(
            "Disk: {ok} file(s) to the Recycle Bin, {b} freed.",
            "Disco: {ok} archivo(s) a la Papelera, {b} liberados.",
            "Disco: {ok} arquivo(s) para a Lixeira, {b} liberados.",
            "磁盘：{ok} 个文件已移至回收站，释放 {b}。",
            "Disque : {ok} fichier(s) vers la Corbeille, {b} libérés.",
            "Datenträger: {ok} Datei(en) in den Papierkorb, {b} frei.",
        )
        .replace("{ok}", &ok.to_string())
        .replace("{b}", bytes)
    }
    pub fn applied_registry(self, ok: usize, fail: usize) -> String {
        self.pick(
            "Registry: removed {ok}; {fail} failed (HKLM needs admin). Backup written.",
            "Registro: eliminado(s) {ok}; {fail} fallido(s) (HKLM requiere admin). Copia .reg creada.",
            "Registro: removido(s) {ok}; {fail} falhou(falharam) (HKLM requer admin). Backup .reg criado.",
            "注册表：已移除 {ok}；{fail} 个失败（HKLM 需管理员）。已创建备份。",
            "Registre : {ok} supprimé(s) ; {fail} échec(s) (HKLM requiert admin). Sauvegarde créée.",
            "Registry: {ok} entfernt; {fail} fehlgeschlagen (HKLM benötigt Admin). Backup erstellt.",
        )
        .replace("{ok}", &ok.to_string())
        .replace("{fail}", &fail.to_string())
    }
    pub fn applied_privacy(self, ok: usize, bytes: &str) -> String {
        self.pick(
            "Privacy: erased {ok} trace(s), {b} freed.",
            "Privacidad: borrado(s) {ok} rastro(s), {b} liberados.",
            "Privacidade: apagado(s) {ok} rastro(s), {b} liberados.",
            "隐私：已清除 {ok} 条痕迹，释放 {b}。",
            "Confidentialité : {ok} trace(s) effacée(s), {b} libérés.",
            "Datenschutz: {ok} Spuren gelöscht, {b} frei.",
        )
        .replace("{ok}", &ok.to_string())
        .replace("{b}", bytes)
    }
    pub fn applied_launch(self, name: &str) -> String {
        self.pick(
            "Launched uninstaller for {name}.",
            "Desinstalador de {name} iniciado.",
            "Desinstalador de {name} iniciado.",
            "已启动 {name} 的卸载程序。",
            "Désinstalleur de {name} lancé.",
            "Deinstallationsprogramm für {name} gestartet.",
        )
        .replace("{name}", name)
    }
    pub fn err_launch(self, name: &str, e: &str) -> String {
        self.pick(
            "Could not launch {name}: {e}",
            "No se pudo iniciar {name}: {e}",
            "Não foi possível iniciar {name}: {e}",
            "无法启动 {name}：{e}",
            "Impossible de lancer {name} : {e}",
            "{name} konnte nicht gestartet werden: {e}",
        )
        .replace("{name}", name)
        .replace("{e}", e)
    }
    pub fn toggle_done(self, label: &str, enabled: bool) -> String {
        let state = if enabled { self.enabled() } else { self.disabled() };
        self.pick(
            "{label} is now {state}.",
            "{label} ahora está {state}.",
            "{label} agora está {state}.",
            "{label} 现已{state}。",
            "{label} est maintenant {state}.",
            "{label} ist jetzt {state}.",
        )
        .replace("{label}", label)
        .replace("{state}", state)
    }
    pub fn toggle_err(self, label: &str, e: &str) -> String {
        self.pick(
            "{label}: {e} (HKLM needs admin)",
            "{label}: {e} (HKLM requiere admin)",
            "{label}: {e} (HKLM requer admin)",
            "{label}：{e}（HKLM 需管理员）",
            "{label} : {e} (HKLM requiert admin)",
            "{label}: {e} (HKLM benötigt Admin)",
        )
        .replace("{label}", label)
        .replace("{e}", e)
    }

    // confirm prompts
    pub fn confirm_disk(self, n: usize, bytes: &str) -> String {
        self.pick(
            "Send {n} file(s) ({b}) to the Recycle Bin?",
            "¿Enviar {n} archivo(s) ({b}) a la Papelera?",
            "Enviar {n} arquivo(s) ({b}) para a Lixeira?",
            "将 {n} 个文件（{b}）移至回收站？",
            "Envoyer {n} fichier(s) ({b}) vers la Corbeille ?",
            "{n} Datei(en) ({b}) in den Papierkorb verschieben?",
        )
        .replace("{n}", &n.to_string())
        .replace("{b}", bytes)
    }
    pub fn confirm_registry(self, n: usize) -> String {
        self.pick(
            "Delete {n} registry entrie(s)? A .reg backup is written first.",
            "¿Eliminar {n} entrada(s) del registro? Se crea una copia .reg primero.",
            "Excluir {n} entrada(s) do registro? Um backup .reg é criado antes.",
            "删除 {n} 个注册表项？将先创建 .reg 备份。",
            "Supprimer {n} entrée(s) du registre ? Une sauvegarde .reg est créée d’abord.",
            "{n} Registry-Einträge löschen? Zuerst wird ein .reg-Backup erstellt.",
        )
        .replace("{n}", &n.to_string())
    }
    pub fn confirm_privacy(self, n: usize) -> String {
        self.pick(
            "Erase {n} privacy trace(s)? Files go to the Recycle Bin; registry values are backed up first.",
            "¿Borrar {n} rastro(s) de privacidad? Los archivos van a la Papelera; los valores del registro se respaldan primero.",
            "Apagar {n} rastro(s) de privacidade? Os arquivos vão para a Lixeira; os valores do registro são salvos antes.",
            "清除 {n} 条隐私痕迹？文件将移至回收站；注册表值会先备份。",
            "Effacer {n} trace(s) de confidentialité ? Les fichiers vont à la Corbeille ; les valeurs du registre sont sauvegardées d’abord.",
            "{n} Datenschutzspuren löschen? Dateien kommen in den Papierkorb; Registry-Werte werden zuvor gesichert.",
        )
        .replace("{n}", &n.to_string())
    }
    pub fn confirm_uninstall(self, name: &str) -> String {
        self.pick(
            "Launch the uninstaller for {name}? It runs the vendor's own removal program.",
            "¿Iniciar el desinstalador de {name}? Ejecuta el programa de eliminación del proveedor.",
            "Iniciar o desinstalador de {name}? Ele executa o programa de remoção do fabricante.",
            "启动 {name} 的卸载程序？它将运行厂商自带的卸载程序。",
            "Lancer le désinstalleur de {name} ? Il exécute le programme de suppression de l’éditeur.",
            "Deinstallationsprogramm für {name} starten? Es führt das Entfernungsprogramm des Herstellers aus.",
        )
        .replace("{name}", name)
    }
    pub fn confirm_oneclick(self, files: usize, bytes: &str, reg: usize) -> String {
        self.pick(
            "Run full maintenance now? Send {f} file(s) ({b}) to the Recycle Bin and remove {reg} registry entrie(s). A .reg backup is written first.",
            "¿Ejecutar el mantenimiento completo ahora? Enviar {f} archivo(s) ({b}) a la Papelera y eliminar {reg} entrada(s) del registro. Se crea una copia .reg primero.",
            "Executar a manutenção completa agora? Enviar {f} arquivo(s) ({b}) para a Lixeira e remover {reg} entrada(s) do registro. Um backup .reg é criado antes.",
            "立即执行完整维护？将 {f} 个文件（{b}）移至回收站并移除 {reg} 个注册表项。将先创建 .reg 备份。",
            "Lancer la maintenance complète ? Envoyer {f} fichier(s) ({b}) vers la Corbeille et supprimer {reg} entrée(s) du registre. Une sauvegarde .reg est créée d’abord.",
            "Vollständige Wartung jetzt ausführen? {f} Datei(en) ({b}) in den Papierkorb und {reg} Registry-Einträge entfernen. Zuerst wird ein .reg-Backup erstellt.",
        )
        .replace("{f}", &files.to_string())
        .replace("{b}", bytes)
        .replace("{reg}", &reg.to_string())
    }
    pub fn applied_oneclick(self, dok: usize, freed: &str, rok: usize, rfail: usize) -> String {
        self.pick(
            "Maintenance done: {dok} file(s) to the Recycle Bin ({freed}); registry removed {rok}, {rfail} failed.",
            "Mantenimiento completado: {dok} archivo(s) a la Papelera ({freed}); registro eliminado {rok}, {rfail} fallido(s).",
            "Manutenção concluída: {dok} arquivo(s) para a Lixeira ({freed}); registro removido {rok}, {rfail} falhou(falharam).",
            "维护完成：{dok} 个文件已移至回收站（{freed}）；注册表已移除 {rok}，{rfail} 个失败。",
            "Maintenance terminée : {dok} fichier(s) vers la Corbeille ({freed}) ; registre : {rok} supprimé(s), {rfail} échec(s).",
            "Wartung fertig: {dok} Datei(en) in den Papierkorb ({freed}); Registry {rok} entfernt, {rfail} fehlgeschlagen.",
        )
        .replace("{dok}", &dok.to_string())
        .replace("{freed}", freed)
        .replace("{rok}", &rok.to_string())
        .replace("{rfail}", &rfail.to_string())
    }
}
