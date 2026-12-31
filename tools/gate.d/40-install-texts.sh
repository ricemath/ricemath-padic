step "User install text does not claim registry absence"
python3 -I tools/check_install_texts.py --self-test
python3 -I tools/check_install_texts.py
