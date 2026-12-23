panels-ai-notes = एआई नोट्स ({ $count })
panels-local-branches = स्थानीय ब्रांचें
panels-remotes = रिमोट रिपॉज़िटरी
panels-worktrees = वर्कट्री
panels-stashes = स्टैश
panels-patches = पैच
panels-pull-requests = पुल अनुरोध
panels-issues = समस्याएँ
panels-teams-and-conflict-prevention = टीम और संघर्ष रोकथाम
panels-tags = टैग
panels-submodules = सब- मॉड्यूल्स
panels-sidebar-sections = बाजू पट्टी खण्ड
panels-choose-which-sections-appear-and-set = चुनें कि कौन से खण्ड दिखाई देंगे तथा उनका क्रम सेट करें. सक्रिय चेतावनी खण्ड को वापस ला सकती है.

panels-move-section =
    { $direction ->
        [up] { $section } ऊपर जाएँ
       *[down] { $section } नीचे खिसकाएँ
    }

panels-reset-to-default = डिफ़ॉल्ट में रीसेट करें
panels-done = हो गया
panels-collapse-panel-ctrl-j = फलक संकुचित करें (Ctrl+J)
panels-agents = एजेंट
panels-list = सूची
panels-loading = लोड हो रहा है…
panels-viewing = देख रहे हैं
panels-customize-sidebar-sections = किनारा पट्टी अनुकूलित करें
panels-filter-ctrl-alt-f = फ़िल्टर (Ctrl + Alt + f)
panels-clean-up-local-branches = स्थानीय ब्रांचेस साफ़ करें
panels-local-heading = स्थानीय
panels-add-a-remote = रिमोट जोड़ें
panels-remote-heading = रिमोट
panels-fetch = फ़ेच { $remote }
panels-remote-details-for = { $remote } के लिए रिमोट विवरण
panels-open-remote = रिमोट खोलें: { $remote }
panels-hide-all-remote-branches = सभी { $remote } शाखाओं को छुपाएँ
panels-show-all-remote-branches = सभी { $remote } शाखाएँ दिखाएँ
panels-remove = { $remote } मिटाएँ
panels-add-a-new-worktree = एक नया वर्कट्री जोड़ें
panels-worktrees-heading = वर्कट्री
panels-main-worktree = मुख्य वर्कट्री
panels-open-worktree = वर्कट्री खोलें
panels-lock-worktree = वर्कट्री लॉक करें
panels-unlock-worktree = वर्कट्री अनलॉक करें
panels-remove-worktree = वर्कट्री हटाएं
panels-remove-worktree-and-delete-branch = वर्कट्री हटाएं और ब्रांच डिलीट करें…
panels-gitflow-settings = Gitflow विन्यास
panels-start-feature = सुविधा शुरू करें
panels-start-hotfix = हॉटफ़िक्स प्रारंभ करें
panels-start-release = रिलीज़ शुरू करें

panels-right-click-to-finish-gitflow =
    { $kind ->
        [feature] इस विशेषता को समाप्त करने के लिए दायाँ क्लिक करें
        [release] इस रिलीज को समाप्त करने के लिए दायाँ क्लिक करें
       *[hotfix] इस हॉटफ़िक्स को समाप्त करने के लिए दायाँ क्लिक करें
    }

panels-finish = { $branch } समाप्त करें
panels-stop-tracking = ट्रैकिंग बंद करें { $pattern }
panels-another-user = दूसरा उपयोगकर्ता
panels-you = आप
panels-locked-by = { $owner } द्वारा तालाबंद
panels-unlock = ताला खोलें { $file }
panels-force-unlock = बलपूर्वक ताला खोलें
panels-force-unlock-2 = बलपूर्वक ताला खोलें
panels-force-unlock-this-file = क्या इस फ़ाइल का लॉक बलपूर्वक हटाएँ?
panels-remove-the-git-lfs-lock-on = { $file } पर Git LFS लॉक हटाएँ?
panels-could-not-verify-git-lfs-locks = Git LFS ताला सत्यापित नहीं कर सका.
panels-no-patterns-tracked-yet-right-click = अभी तक कोई पैटर्न ट्रैक नहीं किया गया है. LFS के साथ इसकी क़िस्म को ट्रैक करने के लिए किसी फ़ाइल पर दायाँ क्लिक करें.
panels-stashes-heading = स्टैश
panels-patches-heading = पैच
panels-save-uncommitted-changes-as-a-patch = पैच के रूप में अ- कमिट परिवर्तनों को सहेजें…
panels-apply-a-patch-file = पैच फ़ाइल लागू करें…
panels-share-a-private-patch = निजी पैच साझा करें…
panels-teams-heading = टीम
panels-checking-for-conflicts = कॉन्फ्लिक्ट की जाँच कर रहे हैं…
panels-conflict-prevention-is-off-for-this = इस भंडार के लिए संघर्ष रोकथाम अक्षम है.
panels-merge-target = मर्ज लक्ष्य { $target }
panels-last-checked = अंतिम बार जाँचा गया  { $time }
panels-no-conflicts-in-the-committed-changes = कमिट किए गए परिवर्तनों में कोई संघर्ष नहीं.
panels-potential-conflicts-in-committed-changes-pick = कमिट किए गए परिवर्तनों में संभावित विरोधाभास. दोनों संकेतों की तुलना करने के लिए एक फ़ाइल चुनें.
panels-compare = तुलना करें
panels-compare-with = { $file } की तुलना { $target } से करें
panels-compare-2 = तुलना करें { $file }
panels-tags-heading = टैग
panels-add-submodule = सब- मॉड्यूल जोड़ें
panels-submodules-heading = सब- मॉड्यूल्स
panels-this-submodule-is-in-sync-with = यह सब- मॉड्यूल आपके भंडार के साथ सिंक है.
panels-this-submodule-is-out-of-sync = यह सबमॉड्यूल आपके रिपॉज़िटरी के साथ सिंक नहीं है।
panels-your-submodule-directory-has-not-been = आपका सब- मॉड्यूल डिरेक्ट्री प्रारंभ नहीं किया गया है.
panels-this-submodule-has-a-conflict = इस सब- मॉड्यूल में एक विरोधाभास है.
panels-inspect-submodule = सबमॉड्यूल की जाँच करें
panels-open-submodule = उप- मॉड्यूल खोलें: { $path }
panels-initialize = { $path } इनिशियलाइज़ करें
panels-update = { $path } अपडेट करें
panels-delete-this-submodule = इस सब- मॉड्यूल को मिटाएँ
panels-remove-2 = हटाएँ
panels-remove-local-changes-must-be-committed = { $path } हटाएँ? स्थानीय बदलाव पहले कमिट किए जाने चाहिए, स्टैश किए जाने चाहिए, या बैकअप लिए जाने चाहिए।
panels-remove-this-submodule = इस सब- मॉड्यूल को मिटाएं?
panels-upstream-gone = अपस्ट्रीम गायब है
panels-hide-in-the-graph = ग्राफ में छुपाएँ
panels-show-in-the-graph = ग्राफ में दिखाएँ
panels-the-upstream-branch-no-longer-exists = अपस्ट्रीम ब्रांच { $upstream } स्थानीय रूप से मौजूद नहीं है। प्रूनिंग के साथ फ़ेच करें या एक नई अपस्ट्रीम सेट करें।
panels-checked-out = चेक आउट किया गया
panels-double-click-to-open-its-worktree = वर्कट्री खोलने के लिए डबल-क्लिक करें
panels-double-click-to-check-out-and = स्थानीय शाखा को चेकआउट करने के लिए दोहरा क्लिक करें और यदि यह पीछे है तो इसे तेजी से आगे बढ़ाएँ
panels-double-click-to-checkout = चेकआउट के लिए दोहरा क्लिक करें

panels-hide-all =
    { $what ->
        [local] सभी स्थानीय शाखाओं को छुपाएँ
        [remote] सभी रिमोट छुपाएँ
       *[tag] सभी टैग छुपाएँ
    }

panels-show-all =
    { $what ->
        [local] सभी स्थानीय शाखाएँ दिखाएँ
        [remote] सभी रिमोट दिखाएँ
       *[tag] सभी टैग दिखाएँ
    }

panels-local = स्थानीय
panels-remote = रिमोट
panels-pull-requests-2 = पुल अनुरोध
panels-teams = टीम
panels-expand-panel-ctrl-j = फलक विस्तारित करें (Ctrl+J)
panels-focus-section = { $section } सेक्शन पर ध्यान दें
panels-restore-sidebar-sections = बाजू पट्टी खण्डों को बहाल करें
panels-no-matching-files = कोई मेल खाती फ़ाइलें नहीं.
panels-this-folder-is-empty = यह फ़ोल्डर खाली है.
panels-loading-files = फ़ाइलें लोड कर रहा है…
panels-all-changes = सभी परिवर्तन
panels-tracked-changes-only = सिर्फ ट्रैक किए गए परिवर्तन
panels-keep-staged-changes = स्टेज किए गए बदलाव बनाए रखें
panels-untracked-files-only = केवल ट्रैक न की गई फ़ाइलें
panels-include-staged-unstaged-and-untracked-files = स्टेज की गई, स्टेज नहीं की गई और अनट्रैक्ड फ़ाइलों को शामिल करें।
panels-new-untracked-files-stay-in-the = नई अनट्रैक फ़ाइलें कार्यशील फ़ोल्डर में रहेंगी.
panels-stash-changes-and-new-files-while = स्टेज की गई बदलावों को यथावत रखते हुए बदलावों और नई फ़ाइलों को स्टैश करें।
panels-leave-tracked-edits-and-the-index = ट्रैक किए गए संपादन और निर्देशिका को स्थान पर छोड़ दें.

panels-a-file-with-staged-and-unstaged =
    { "" }
    स्टेज की गई और स्टेज नहीं की गई परिवर्तनों वाली फ़ाइल दोनों गणनाओं में दिखाई देती है।

panels-discard-summary =
    { $count ->
        [one] { $count } फ़ाइल प्रभावित
       *[other] { $count } फ़ाइलें प्रभावित
    }

    स्टेज की गई  { $staged }
    स्टेज नहीं की गई  { $unstaged }
    ट्रैक नहीं की गई  { $untracked }{ $overlap }

    फ़ाइलों को पुनर्प्राप्त करने के लिए Actions में Undo या discard backup का उपयोग करें।

panels-resolve-the-files-to-keep-the = फिर से लागू किए गए परिवर्तनों को रखने के लिए फ़ाइलों को हल करें.
panels-stash-pop-stopped-on-conflicts = कॉन्फ्लिक्ट पर स्टैश पॉप रुका
panels-stash-apply-stopped-on-conflicts = कॉन्फ्लिक्ट पर स्टैश अप्लाई रुका
panels-resolve-the-files-on-the-new = नए शाखा पर फ़ाइलों को हल करें.
panels-stash-branch-stopped-on-conflicts = कॉन्फ्लिक्ट पर स्टैश ब्रांच रुका
panels-pull-completed-with-autostash-conflicts = ऑटोस्टैश कॉन्फ्लिक्ट के साथ पुल पूरा हुआ
panels-the-upstream-changes-are-on-the = अपस्ट्रीम परिवर्तन शाखा पर हैं. स्थानीय परिवर्तनों को हल करें जिसे Git ने पुनः लागू किया है.
panels-other-conflicts-remain = अन्य कॉन्फ्लिक्ट बने हुए हैं
panels-stash-conflicts-resolved = स्टैश कॉन्फ्लिक्ट हल किए गए

panels-recovery-summary =
    { $scope ->
        [stash] स्टैश पथ · { $unresolved } अनसुलझा · { $staged } स्टेज की गई · { $unstaged } स्टेज नहीं की गई
       *[conflict] कॉन्फ्लिक्ट पथ · { $unresolved } अनसुलझा · { $staged } स्टेज की गई · { $unstaged } स्टेज नहीं की गई
    }

panels-retained-stash = रखा गया स्टैश · { $sha }· { $message }
panels-check-stashes-for-the-copy-git = संघर्ष के बाद सहेजी गई Git प्रतिलिपि के लिए Stashes जाँचें.
panels-the-original-stash-is-absent-from = मूल स्टैश वर्तमान स्टैश सूची से अनुपस्थित है।

panels-review-resolved-stash-paths =
    { $count ->
        [one] कमिट करने या स्टैश हटाने से पहले { $count } हल की गई पथ और कोई अन्य पुनः लागू किए गए परिवर्तनों की समीक्षा करें।
       *[other] कमिट करने या स्टैश हटाने से पहले { $count } हल की गई पथ और कोई अन्य पुनः लागू किए गए परिवर्तनों की समीक्षा करें।
    }

panels-review-stash = स्टैश की समीक्षा करें
panels-dismiss = खारिज करें
panels-partially-staged = आंशिक रूप से स्टेज की गई
panels-partially-staged-2 = { $path } (आंशिक रूप से स्टेज की गई)

panels-partially-staged-this-file-has-staged =
    { "" }
    आंशिक रूप से स्टेज की गई · इस फ़ाइल में स्टेज की गई और स्टेज नहीं की गई परिवर्तन हैं।

panels-collapse-all = सब कुछ समेकित करें
panels-expand-all = सभी फैलाएँ

panels-file-changes-in-working-directory =
    { $count ->
        [one] कार्यशील डिरेक्ट्री में { $count } फ़ाइल परिवर्तन
       *[other] कार्यशील डिरेक्ट्री में { $count } फ़ाइल परिवर्तन
    }

panels-view-changes = परिवर्तन देखें
panels-back-to-history = इतिहास में वापस जाएँ
panels-move-to-bottom = नीचे ले जाएँ
panels-move-to-right = दाएँ खिसकाएँ
panels-recompose-with-ai = एआई के साथ पुनः कम्पोज करें
panels-sorted-by-path-click-to-sort = पथ के द्वारा छांटा गया (स्थिति के द्वारा छांटने के लिए क्लिक करें)
panels-sorted-by-status-click-to-sort = स्थिति के अनुसार छांटा गया (पथ के अनुसार छांटने के लिए क्लिक करें)
panels-path = पथ
panels-tree = ट्री
panels-resolve-the-conflicts-or-abort-the = परिवर्तनों को फेंकने से पहले परस्पर विरोधों को हल करें या ऑपरेशन छोड़ दें.
panels-checking-discard = हटाने के लिए परिवर्तनों की जाँच करना…
panels-review-discard = समीक्षा खारिज करें
panels-discard-all = सब कुछ खारिज करें
panels-discard-all-changes = सभी परिवर्तनों को मिटाएं?
panels-cannot-preview-discard = पूर्वावलोकन खारिज नहीं किया जा सकता
panels-check-again = फिर से जाँच करें
panels-close = बंद करें
panels-pulled-branch = पुल की गई ब्रांच
panels-stashed-local-changes = स्थानीय परिवर्तन स्टैश किए गए
panels-current-changes = वर्तमान परिवर्तन
panels-stashed-changes = स्टैश किए गए बदलाव
panels-discard-all-changes-2 = सभी बदलाव छोड़ें

panels-file-changes-on-branch =
    { $count ->
        [one] { $count } फ़ाइल में बदलाव, ब्रांच
       *[other] { $count } फ़ाइल परिवर्तनों पर
    }

panels-compose-commits-with-ai = AI के साथ कम्पोज कमिट
panels-conflicts-in-progress = प्रगति में संघर्ष

panels-file-conflicts-were-found =
    { $count ->
        [one] एक फ़ाइल संघर्ष मिला
       *[other] { $count } फ़ाइल परस्पर विरोध मिले
    }

panels-conflicted-files = परस्पर विरोधी फ़ाइलें ({ $count })
panels-mark-all-resolved = सभी हल किए चिह्नित करें
panels-current = वर्तमान
panels-incoming = आने वाला
panels-take-current = वर्तमान संस्करण चुनें ({ $branch })
panels-take-incoming = आने वाला संस्करण चुनें ({ $branch })
panels-open-in-the-merge-tool = मर्ज टूल में खोलें
panels-mark-resolved = हल किया गया चिह्नित करें
panels-filter-changed-files = फ़िल्टर परिवर्धित फ़ाइलें
panels-clear = साफ करें
panels-files-shown-of-total = { $label } ({ $total } में से { $shown })
panels-unstaged-files = स्टेज नहीं की गई फ़ाइलें
panels-stage-all-including-hidden = फ़िल्टर द्वारा छिपी हुई फ़ाइलों सहित सभी परिवर्तनों को स्टेज करें
panels-stage-all = सभी स्टेज करें
panels-stage-all-changes = सभी स्टेज करें
panels-no-unstaged-changes = कोई स्टेज नहीं की गई फ़ाइलें
panels-no-unstaged-files-match-the-filter = फ़िल्टर से मेल खाने वाली कोई स्टेज नहीं की गई फ़ाइलें
panels-working-directory-clean = कार्यशील डिरेक्ट्री साफ़ है
panels-stage-file = फ़ाइल स्टेज करें
panels-staged-files = स्टेज की गई फ़ाइलें
panels-unstage-all-including-hidden = सभी परिवर्तनों को अनस्टेज करें, फ़िल्टर द्वारा छिपी हुई फ़ाइलों सहित
panels-unstage-all = सभी को स्टेज से हटाएँ
panels-unstage-all-changes = सभी को स्टेज से हटाएँ
panels-unstage-file = फ़ाइल को स्टेज से हटाएँ
panels-no-staged-files-match-the-filter = फ़िल्टर से मेल खाने वाली कोई स्टेज की गई फ़ाइलें नहीं
panels-commit = कमिट
panels-patch = पैच
panels-stash = स्टैश
panels-amend-previous-commit-option = पिछला कमिट संपादित करें
panels-generate-a-commit-message-with-ai = AI के साथ एक कमिट संदेश उत्पन्न करें
panels-review-ai-context = एआई संदर्भ समीक्षा…
panels-could-not-generate-a-commit-message = कमिट संदेश उत्पन्न नहीं कर सका. { $error }
panels-copy-error = नक़ल त्रुटि
panels-ai-settings = एआई विन्यास
panels-share-your-uncommitted-changes-as-a = अपने अनकमित परिवर्तनों को एक .patch फ़ाइल के रूप में साझा करें, ब्रांच को पुश किए बिना। अनट्रैक्ड फ़ाइलों को पहले स्टेज किया जाना चाहिए। कोई भी GitCraft या git apply से इसे लागू कर सकता है।
panels-stash-title = स्टैश शीर्षक
panels-name-the-stash-with-ai = AI के साथ स्टैश का नाम दें
panels-commit-options = कमिट विकल्प
panels-compose-with-ai = एआई के साथ कम्पोज करें
panels-split-your-changes-into-focused-commits = AI के साथ अपने परिवर्तनों को फोकस्ड कमिट में विभाजित करें
panels-explain-the-working-changes-with-ai = एआई के साथ कार्यशील परिवर्तनों को समझाएं
panels-unavailable = अनुपलब्ध
panels-git-default-key = Git डिफ़ॉल्ट कुंजी
panels-off = बन्द
panels-author = लेखक · { $author }
panels-this-amend-keeps-as-the-author = यह एमेंड { $author } को लेखक के रूप में रखता है।
panels-signing = हस्ताक्षर · { $signing }

panels-effective-git-signing-configuration-for-this =
    इस वर्कट्री के लिए प्रभावी Git साइनिंग कॉन्फ़िगरेशन
    { $signing }

panels-reading-git-identity = Git पहचान पढ़ें…
panels-push-after-committing = कमिट करने के बाद पुश करें
panels-co-authors = सह- लेखक:
panels-adds-a-co-authored-by-line = हर व्यक्ति के लिए Co-authored-by पंक्ति जोड़ता है (एक से अधिक नामों को कॉमा से अलग करें)
panels-name-email = नाम <email>, …
panels-skip-git-hooks = Git हुक्स छोड़ें
panels-add-a-signed-off-by-trailer = अपनी Git पहचान का उपयोग करके Signed-off-by पंक्ति जोड़ें
panels-sign-off-dco = सहमति जोड़ें (DCO, Signed-off-by)
panels-amend-message-only = सिर्फ संदेश संपादित करें
panels-staged-unstaged-stay = { $staged } स्टेज की गई · { $unstaged } स्टेज नहीं की गई रहें
panels-commit-includes-the-staged-changes-unstaged = कमिट में स्टेज की गई परिवर्तन शामिल हैं। स्टेज नहीं किए गए संपादन और अनट्रैक्ड फ़ाइलें वर्किंग फ़ोल्डर में रहती हैं।
panels-scope = स्कोप
panels-waiting-for-git = Git की प्रतीक्षा कर रहा है
panels-no-tracked-changes-for-a-patch = पैच के लिए कोई ट्रैक किए गए परिवर्तन नहीं
panels-save-patch = पैच सहेजें
panels-no-changes-in-this-scope = इस स्कोप में कोई परिवर्तन नहीं

panels-stash-changes-to-files =
    { $count ->
        [one] { $count } फ़ाइल में स्टैश परिवर्तन
       *[other] { $count } फ़ाइलों में स्टैश परिवर्तन
    }

panels-resolve-conflicts-to-commit =
    { $count ->
        [one] कमिट करने के लिए { $count } संघर्ष हल करें
       *[other] कमिट करने के लिए { $count } परस्पर विरोधों को हल करें
    }

panels-commit-and-merge = कमिट तथा सम्मिलित करें
panels-no-changes-to-commit = कमिट करने के लिए कोई परिवर्तन नहीं
panels-stage-files-to-commit = कमिट के लिए फ़ाइलें स्टेज करें
panels-type-a-message-to-commit = कमिट करने के लिए संदेश टाइप करें
panels-amend-previous-commit = पिछला कमिट संपादित करें
panels-amend-previous-commit-and-push = पिछला कमिट तथा पुश संपादित करें

panels-commit-changes-to-files =
    { $count ->
        [one] { $count } फ़ाइल में परिवर्तनों को कमिट करें
       *[other] { $count } फ़ाइलों में परिवर्तनों को कमिट करें
    }

panels-commit-changes-to-files-and-push =
    { $count ->
        [one] { $count } फ़ाइल में परिवर्तनों को कमिट करें तथा पुश करें
       *[other] { $count } फ़ाइलों में परिवर्तनों को कमिट करें तथा पुश करें
    }

panels-wait-for-the-running-commit-to = फिर से कमिट करने से पहले चल रहे कमिट को पूरा होने तक इंतजार करें.
panels-resolve-and-stage-every-conflicted-file = कमिट करने से पहले प्रत्येक कॉन्फ्लिक्टेड फ़ाइल को हल करें और स्टेज करें।
panels-amend-a-published-commit = प्रकाशित कमिट संपादित करें?
panels-this-commit-is-already-on-its = यह कमिट पहले से ही अपने अपस्ट्रीम शाखा पर है. इसे संशोधित करने से इसकी आईडी बदल जाती है और एक बल पुश की आवश्यकता हो सकती है.
panels-amend-commit = कमिट संशोधित करें
panels-filter-visible-files = दृश्य फ़ाइलें फ़िल्टर करें
panels-retry-folder-load = फ़ोल्डर लोड पुनः प्रयास करें
panels-submodule-at = { $commit } पर सबमॉड्यूल
panels-this-path-contains-bytes-outside-utf = इस पथ में UTF-8 से बाहर के बाइट्स हैं और इसे खोला नहीं जा सकता।
panels-loading-commit = कमिट लोड कर रहा है…
panels-commit-label = कमिट:
panels-copy-commit-sha = कॉममिट की नक़ल करें
panels-close-esc = बंद करें (Esc)
panels-explain-this-commit-with-ai = इस कमिट को एआई के साथ समझाएं
panels-verified-signature = हस्ताक्षर सत्यापित
panels-bad-signature = खराब हस्ताक्षर
panels-valid-signature-unknown-trust = वैध हस्ताक्षर, अज्ञात विश्वसनीयता
panels-expired-signature = हस्ताक्षर की मियाद ख़त्म
panels-signature-key-expired = हस्ताक्षर कुंजी की मियाद खत्म हो गई
panels-signature-key-revoked = हस्ताक्षर कुंजी रद्द
panels-signature-could-not-be-checked = हस्ताक्षर जाँच नहीं किया जा सका
panels-authored-date = लेखक { $date }
panels-based-on = इस पर आधारित
panels-parent = पैरेंट
panels-more-parents = +{ $count } अधिक
panels-compare-with-2 = इसके साथ तुलना करें
panels-parent-2 = पैरेंट { $number } · { $sha }
panels-delete-reviewed-stash = समीक्षा की गई स्टैश हटाएं
panels-delete-the-saved-copy-after-reviewing = अपनी फ़ाइलों की समीक्षा करने के बाद सहेजी गई प्रतिलिपि मिटाएँ
panels-resolve-the-conflicts-first = पहले विरोधाभासों को हल करें
panels-modified-count = { $count } संशोधित
panels-added-count = + { $count } जोड़ा गया
panels-deleted-count = − { $count } हटाए गए
panels-files = फ़ाइलें
panels-include-unchanged-files = अपरिवर्तित फ़ाइलें शामिल करें
panels-browse-every-file-in-this-commit = इस कमिट में प्रत्येक फ़ाइल देखें, जिनमें वे फ़ाइलें भी शामिल हैं जिन्हें इसने बदला नहीं है
panels-loading-files-2 = फ़ाइलें लोड कर रहा है…
panels-no-file-changes-to-show = दिखाने के लिए कोई फ़ाइल परिवर्तन नहीं.
panels-the-stash-or-conflict-state-changed = स्टैश या कॉन्फ्लिक्ट स्थिति बदल गई है। हटाने से पहले इसे फिर से देखें।
panels-delete-the-saved-stash-after-reviewing = पुनः लागू की गई फ़ाइलों की समीक्षा करने के बाद सहेजे गए स्टैश { $sha } ({ $message }) को हटाएं?
panels-delete-reviewed-stash-2 = समीक्षा की गई स्टैश हटाएं?
panels-delete-stash = स्टैश हटाएं
panels-resolve-the-current-conflicts-before-deleting = सहेजे गए स्टैश को हटाने से पहले वर्तमान कॉन्फ्लिक्ट को हल करें।
panels-compare-with-upstream = अपस्ट्रीम के साथ तुलना करें
panels-viewing-diff-between-a-commit-and = कमिट और डब्ल्यूआईपी के बीच डिफ देख रहा है
panels-combined-changes = संयुक्त परिवर्तन
panels-viewing-diff-between-2-commits = 2 कमिट के बीच diff देख रहा है
panels-close-comparison-esc = तुलना बंद करें (Esc)
panels-from = से
panels-to = दो
panels-working-directory = कार्यशील डिरेक्ट्री
panels-copy = कॉपी { $sha }
panels-the-upstream-is-a-local-branch = अपस्ट्रीम एक स्थानीय ब्रांच है।
panels-comparison-uses-a-snapshot-of-fetch = तुलना { $remote } का एक स्नैपशॉट उपयोग करती है। अनुरोध किए जाने पर फ़ेच स्थिति: { $status }
panels-swap-endpoints = एंडपॉइंट बदलें

panels-files-changed =
    { $count ->
        [one] { $count } फ़ाइल बदला गया
       *[other] { $count } फ़ाइलें बदली गईं
    }

panels-clear-selection-esc = चयन साफ करें (Esc)
panels-selected-commit-actions = चयनित कमिट क्रियाएँ
panels-interactive-rebase = इंटरएक्टिव रीबेस

panels-drop-commits =
    { $count ->
        [one] { $count } कमिट हटाएं
       *[other] { $count } कमिट हटाएं
    }

panels-commits-selected =
    { $count ->
        [one] { $count } कमिट चुना गया
       *[other] { $count } कमिट चयनित
    }

panels-select-consecutive-commits-to-see-their = उनके संयुक्त परिवर्तनों को देखने के लिए लगातार कमिट चुनें.
panels-commit-summary = कमिट सारांश
panels-description = विवरण
panels-no-spelling-suggestions = कोई वर्तनी सुझाव नहीं
