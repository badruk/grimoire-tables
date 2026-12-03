# settings: status_mode=1
# env: TZ=UTC
# The Tables widget in a notebook's frame: list, search, detail, then the list again in Classic.
# Run by tools/headless.sh, which installs the package into the data root first.
# Hit ids: 1 topic, 2 search field, 3 clear, 4 back, 100.. keys ("1234567890qwertyuiopasdfghjklzxcvbnm",
# then 136 backspace, 137 space, 138 done), 1000+i result rows.
clock 1700000000
wait 3600
tap library add
tap library add.new-notebook
wait 100
tap 1564 2254
wait 300
expect screen is editor
tap panel widgets
wait 300
tap panel widgets.io.github.badruk.tables
wait 500
expect editor.widgets is 1 io.github.badruk.tables
expect editor.widget.0.error is
shot 01-list
tap panel widget.0.hit.2
wait 300
tap panel widget.0.hit.119
wait 150
tap panel widget.0.hit.128
wait 150
tap panel widget.0.hit.120
wait 150
tap panel widget.0.hit.134
wait 150
tap panel widget.0.hit.131
wait 150
tap panel widget.0.hit.127
wait 150
expect editor.widget.0.status is list 6 planck
shot 02-search
drag touch 1000 900 1000 600 5
wait 300
expect editor.widget.0.status is list 6 planck
shot 02b-dragged
drag touch 1000 600 1000 900 5
wait 300
expect editor.widget.0.status is list 6 planck
tap panel widget.0.hit.138
wait 300
tap panel widget.0.hit.1000
wait 300
expect editor.widget.0.status is detail 6 planck
shot 03-detail
tap panel widget.0.close
wait 300
expect editor.widgets is 0
tap panel library
wait 500
expect screen is library
tap library settings
wait 200
tap library settings.cat.1
wait 100
tap library theme
wait 300
expect settings.theme is classic
tap library done
wait 300
tap library card.1
wait 500
expect screen is editor
tap panel widgets
wait 300
tap panel widgets.io.github.badruk.tables
wait 500
expect editor.widget.0.error is
shot 04-list-classic
quit
