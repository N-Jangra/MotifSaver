CARGO ?= cargo
AUTOSTART = $(HOME)/.config/autostart/motifsaver.desktop
MENU = $(HOME)/.local/share/applications/motifsaver.desktop
ICON = $(HOME)/.local/share/icons/hicolor/scalable/apps/motifsaver.svg

.PHONY: build run daemon web menu autostart extension deb package uninstall test clean help

build:  ## Build the release programs
	$(CARGO) build --release

run: build  ## Cover every screen until any input
	target/release/motifsaver-view

daemon: build  ## Run the daemon in this terminal
	target/release/motifsaverd

web: build  ## Open the settings page
	target/release/motifsaver web --open

menu: build  ## Add MotifSaver to the app menu, run from this folder
	mkdir -p $(dir $(MENU)) $(dir $(ICON))
	cp packaging/motifsaver.svg $(ICON)
	printf '[Desktop Entry]\nType=Application\nName=MotifSaver\nComment=Screensaver settings\nIcon=motifsaver\nExec="%s" web --open\nCategories=Settings;\nStartupWMClass=chrome-127.0.0.1__motifsaver-Default\n' \
		"$(CURDIR)/target/release/motifsaver" > $(MENU)

autostart: build  ## Start the daemon at every login, from this folder
	mkdir -p $(dir $(AUTOSTART))
	printf '[Desktop Entry]\nType=Application\nName=MotifSaver\nExec="%s"\nNoDisplay=true\n' \
		"$(CURDIR)/target/release/motifsaverd" > $(AUTOSTART)

EXTENSION = $(HOME)/.local/share/gnome-shell/extensions/motifsaver@local

extension: build  ## Install the GNOME extension for the MotifSaver password
	mkdir -p $(EXTENSION)
	cp gnome-extension/motifsaver@local/* $(EXTENSION)/
	rm -f $(EXTENSION)/motifsaver-auth
	@echo "The extension needs the checker in /usr/bin: sudo install -m755 target/release/motifsaver-auth /usr/bin/"
	@echo "Log out and in, then run: gnome-extensions enable motifsaver@local"

deb:  ## Build the Debian package into dist/
	packaging/build-deb.sh

package: deb  ## The same as deb

uninstall:  ## Stop it and remove the login and app menu entries
	-pkill -x motifsaverd
	-pkill -f '[m]otifsaver web'
	rm -f $(AUTOSTART) $(MENU) $(ICON)
	rm -rf $(EXTENSION)

test:  ## Run the tests
	$(CARGO) test

clean:  ## Delete everything built, including dist/
	$(CARGO) clean
	rm -rf dist

help:  ## List these commands
	@sed -n 's/^\([a-z]*\):.*## \(.*\)/\1\t\2/p' $(MAKEFILE_LIST) | expand -t12
