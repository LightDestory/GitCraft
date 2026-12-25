workspaces-failed = असफल
workspaces-succeeded = सफल
workspaces-scan-for-repositories = भंडार के लिए स्कैन करें

workspaces-checked-folders =
    { $count ->
        [one] { $count } फ़ोल्डर की जाँच की
       *[other] { $count } फ़ोल्डरों की जाँच की
    }

workspaces-close = बंद करें

workspaces-repositories-found =
    { $count ->
        [one] { $count } भंडार मिला
       *[other] { $count } भंडार मिले
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } लिंक्ड वर्कट्री समूहीकृत
       *[other] { $count } लिंक्ड वर्कट्री समूहीकृत
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] फ़ोल्डर% { $count } पढ़ा नहीं जा सका
       *[other] { $count } फ़ोल्डर पढ़ नहीं सका
    }

workspaces-filter-discovered-repositories = खोजे गए भंडार फ़िल्टर करें
workspaces-select-visible = दृश्यमय चुनें
workspaces-clear-visible = साफ दृश्य
workspaces-selected-count = { $count } चुने गए
workspaces-no-git-working-directories-found = कोई Git वर्किंग डायरेक्टरी नहीं मिली।
workspaces-no-repositories-match-the-filter = फ़िल्टर से कोई भंडार मेल नहीं खाता.
workspaces-already-in-favorites = पहले से पसंदीदा में
workspaces-review-discovered-repositories = खोजे गए भंडार की समीक्षा करें
workspaces-add-to-favorites = पसंदीदा में जोड़ें

workspaces-added-to-favorites =
    { $count ->
        [one] पसंदीदा में { $count } भंडार जोड़ा
       *[other] पसंदीदा में { $count } भंडार जोड़े गए
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] चेतावनी: { $count } रिमोट शाखा मिटा दी जाएगी. इसे पहले जैसा नहीं किया जा सकता.
       *[other] चेतावनी: { $count } दूरस्थ शाखाएँ मिटा दी जाएँगी. यह पहले जैसा नहीं किया जा सकता.
    }

workspaces-older-than-days = इससे पुराना (दिन):
workspaces-merge-status = मर्ज स्थिति:
workspaces-any = कोई भी
workspaces-merged = मर्ज किया गया
workspaces-not-merged = विलय नहीं किया गया
workspaces-remote-status = रिमोट स्थितिः
workspaces-has-upstream = अपस्ट्रीम है
workspaces-doesnt-have-upstream = अपस्ट्रीम नहीं है
workspaces-upstream-gone = अपस्ट्रीम चला गया
workspaces-compare-patches-against-the-default-branch = तयशुदा शाखा के खिलाफ पैच की तुलना करें. समान पैच में अलग कमिट हो सकते हैं.
workspaces-include-squash-and-rebase-merged-changes = स्क्वाश- तथा रीबेस- मर्ज किए परिवर्तनों को शामिल करें
workspaces-enter-the-age-in-whole-days = पूरा दिन में आयु भरें.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $total } योग्य शाखा का { $shown }
       *[other] { $total } योग्य शाखाओं में से { $shown }
    }

workspaces-select-all-branches = सभी शाखाएँ चुनें

workspaces-show-excluded =
    { $action ->
        [hide] बाहरी छुपाएँ ({ $count })
       *[show] बाहरी दिखाएँ ({ $count })
    }

workspaces-default-branch = डिफ़ॉल्ट शाखा
workspaces-checked-out-at = { $worktree } पर बाहर चेक किया
workspaces-loading = लोड हो रहा है…
workspaces-no-branches-match-the-current-filters = कोई शाखा मौजूदा फ़िल्टर से मेल नहीं खाती
workspaces-equivalent-patch = समकक्ष पैच
workspaces-not-merged-2 = विलय नहीं किया गया
workspaces-upstream-branch-gone = { $upstream } (चला गया)
workspaces-none = कोई नहीं
workspaces-upstream = अपस्ट्रीम
workspaces-delete-remote-option = रिमोट
workspaces-also-delete-remote-branch = दूरस्थ शाखा { $upstream } भी मिटाएँ

workspaces-delete-branches =
    { $count ->
        [one] { $count } ब्रांच हटाएं
       *[other] { $count } ब्रांच हटाएं
    }

workspaces-clean-up-local-branches = स्थानीय ब्रांच साफ़ करें
workspaces-sparse-checkout = स्पार्स चेकआउट
workspaces-turn-on = चालू करें
workspaces-update = अद्यतन
workspaces-turn-off = बंद करें
workspaces-only-files-matching-these-patterns-stay = केवल फ़ाइलें जो इन पैटर्न से मेल खाती हैं वे कार्यशील फ़ोल्डर में रहती हैं (प्रति पंक्ति एक, .gitignore शैली). बाकी सब कुछ अभी भी भंडार में है.
workspaces-favorites = पसंदीदा
workspaces-open = खोलें
workspaces-recent = हाल के
workspaces-search-repositories = रिपॉज़िटरी खोजें
workspaces-scan-folder = फ़ोल्डर स्कैन करें
workspaces-choose-a-folder-to-scan-for = Git रिपॉज़िटरी के लिए स्कैन करने हेतु एक फ़ोल्डर चुनें
workspaces-read-the-working-copy-and-branch = कार्यशील प्रतिलिपि और शाखा स्थिति फिर से पढ़ें
workspaces-refresh-status = स्थिति ताज़ा करें
workspaces-fetch-all = सभी फ़ेच करें
workspaces-fetch-all-repositories = सभी रिपॉज़िटरी फ़ेच करें
workspaces-pull-all = सभी पुल करें
workspaces-pull-all-repositories = सभी रिपॉज़िटरी पुल करें
workspaces-location = स्थान
workspaces-repository = रिपॉज़िटरी
workspaces-resize-column = स्तम्भ { $title } का आकार बदलें
workspaces-branch = ब्रांच
workspaces-remove-all = सभी मिटाएँ
workspaces-fetch = फ़ेच { $count }

workspaces-open-repositories =
    { $count ->
        [one] { $count } भंडार खोलें
       *[other] { $count } भंडार खोलें
    }

workspaces-no-results-found = कोई परिणाम नहीं मिला
workspaces-none-yet = अभी तक कोई नहीं
workspaces-git-operation-running = Git ऑपरेशन चल रहा है
workspaces-add-repository-to-favorites = पसंदीदा में भंडार जोड़ें
workspaces-remove-repository-from-favorites = पसंदीदा से भंडार हटाएँ
workspaces-worktree-of = { $repository } का वर्कट्री
workspaces-fetch-repository = रिपॉज़िटरी फ़ेच करें
workspaces-open-in-file-manager = फ़ाइल प्रबंधक में खोलें
workspaces-pull-repository = रिपॉज़िटरी पुल करें
workspaces-remove-repository = भंडार मिटाएँ
workspaces-checked = { $age } की जाँच की गई
workspaces-checking = जाँच करना…
workspaces-the-repository-is-unavailable = भंडार अनुपलब्ध है.
workspaces-conflicts = विरोधाभास
workspaces-clean = कोई बदलाव नहीं

workspaces-change-count =
    { $count ->
        [one] { $count } परिवर्तन
       *[other] { $count } परिवर्तन
    }

workspaces-repository-management = रिपॉज़िटरी प्रबंधन
workspaces-no-repositories-to-fetch = फ़ेच करने के लिए कोई रिपॉज़िटरी नहीं है
workspaces-no-repositories-to-pull = पुल करने के लिए कोई रिपॉज़िटरी नहीं है
workspaces-wait-for-the-repositories-being-pulled = पुल या फ़ेच हो रही रिपॉज़िटरी के समाप्त होने की प्रतीक्षा करें
workspaces-wait-for-the-current-repository-operation = इस चयन को लाने या खींचने से पहले मौजूदा भंडार ऑपरेशन के पूरा होने का इंतजार करें

workspaces-bulk-progress =
    { $action ->
        [pull] भंडार निकाल रहे ({ $total } में से { $done } पूर्ण)…
       *[fetch] भंडार प्राप्त कर रहा है ({ $total } में से { $done } पूर्ण)…
    }

workspaces-skipped-the-folder-no-longer-contains = छोड़ा गया { $path }. फ़ोल्डर में अब कार्यक्षेत्र भंडार नहीं है.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $total } रिपॉज़िटरी में से { $done } पुल किए गए
                       *[other] { $total } रिपॉज़िटरी में से { $done } पुल किए गए
                    }
               *[fetch]
                    { $total ->
                        [one] { $total } रिपॉज़िटरी में से { $done } फ़ेच किए गए
                       *[other] { $total } रिपॉज़िटरी में से { $done } फ़ेच किए गए
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $total } रिपॉज़िटरी का { $done } पुल किया गया; { $failed } विफल
                       *[other] { $total } रिपॉज़िटरी का { $done } पुल किया गया; { $failed } विफल
                    }
               *[fetch]
                    { $total ->
                        [one] { $total } रिपॉज़िटरी का { $done } फ़ेच किया गया; { $failed } विफल
                       *[other] { $total } रिपॉज़िटरी का { $done } फ़ेच किया गया; { $failed } विफल
                    }
            }
    }

workspaces-all-repositories = सभी भंडार
workspaces-all-operations = सभी ऑपरेशन
workspaces-any-result = कोई भी परिणाम
workspaces-copy-summary = सारांश नक़ल करें
workspaces-copy-the-time-operation-and-result = प्रत्येक मिलती जुलती प्रविष्टि के लिए समय, ऑपरेशन तथा परिणाम की नक़ल लें. कमांड, आउटपुट तथा भंडार पथ छोड़ दिए गए हैं.

workspaces-entries-shown =
    { $count ->
        [one] { $count } में से { $shown } प्रदर्शित
       *[other] { $count } में से { $shown } प्रदर्शित
    }

workspaces-no-activity-matches-these-filters = इन फ़िल्टर से कोई क्रिया मेल नहीं खाती.
workspaces-no-git-activity-yet = अभी तक कोई Git गतिविधि नहीं है।
workspaces-command-duration = कमांड अवधि
workspaces-command-took-at-least-2-seconds = कमांड में कम से कम2सेकण्ड लगे
workspaces-open-conflict = खुला विरोधाभास
workspaces-review-stash = स्टैश की समीक्षा करें
workspaces-activity-log = क्रिया लॉग
workspaces-plan-main-window = मुख्य विंडो और दैनिक Git
workspaces-stage-1 = चरण 1
workspaces-tabs-toolbar-panels-commit-graph-stage = टैब, टूलबार, पैनल, कमिट ग्राफ़ · स्टेज, कमिट, एमेंड, डिस्कॉर्ड · ब्रांचेस, टैग्स, स्टैशेस · फ़ेच, पुल, पुश · अनडू / रीडू, खोज, गतिविधि लॉग
workspaces-plan-deeper-graph-and-diffs = गहरा ग्राफ़ और डिफ़्स
workspaces-hunk-inline-split-diffs-line-staging = हंक / इनलाइन / स्प्लिट डिफ़्स, लाइन स्टेजिंग, संपादित करें और सहेजें · फ़ाइल इतिहास और ब्लेम · अधिक ग्राफ़ कॉलम, सोलो / छिपाएँ ब्रांचेस · कमिट्स की तुलना करें, अधिक इतिहास लोड करें, इमेज डिफ़्स
workspaces-stage-2 = चरण 2
workspaces-interactive-rebase-merge-conflict-tool-reword = इंटरैक्टिव रीबेस · मर्ज कॉन्फ्लिक्ट औज़ार · रीवर्ड, स्क्वाश, ड्रॉप
workspaces-rewriting-history-and-conflicts = इतिहास और संघर्षों को फिर से लिख रहा है
workspaces-stage-3 = चरण 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = रिमोट, वर्कट्री, सबमॉड्यूल · Gitflow, LFS · प्रमाणपत्र प्रबंधक, SSH, GPG · प्रगति के साथ कार्य कतार
workspaces-repository-management-and-accounts = भंडार प्रबंधन तथा खाता
workspaces-stage-4 = चरण 4
workspaces-command-palette-built-in-terminal-workspaces = कमांड पैलेट · अंतर्निर्मित टर्मिनल · कार्यस्थान, प्रोफ़ाइल, प्राथमिकताएँ · प्रसंग
workspaces-productivity = उत्पादकता
workspaces-stage-5 = चरण 5
workspaces-online-services-ai-and-shipping = ऑनलाइन सेवाएं, एआई और शिपिंग
workspaces-pull-requests-issues-launchpad-cloud-patches =  pull requests, issues, Launchpad · क्लाउड पैच, टीम्स · AI मददगार, एजेंट्स दृश्य · इंस्टॉलर और अद्यतन
workspaces-stage-6 = चरण 6
workspaces-gitcraft-feature-plan = GitCraft विशेषता योजना
workspaces-plan-done = पूर्ण
workspaces-plan-in-progress = प्रगति पर
workspaces-plan-planned = नियोजित
workspaces-workspace-heading = कार्यस्थान
workspaces-repositories-shown = { $total } में से { $shown } दिखाया गया
workspaces-workspaces = कार्यस्थान
workspaces-workspace = कार्यस्थान
workspaces-deleted-the-workspace = कार्यस्थान मिटा दिया
workspaces-workspaces-heading = कार्यस्थान
workspaces-new-workspace = नया कार्यक्षेत्र
workspaces-import = आयात
workspaces-editor-workspace-file = संपादक कार्यस्थान फ़ाइल…
workspaces-gitcraft-workspace-file = GitCraft कार्यस्थान फ़ाइल…
workspaces-all-workspaces = सभी कार्यस्थान
workspaces-choose-a-code-workspace-file = एक .code-workspace फ़ाइल चुनें
workspaces-editor-workspace = संपादक कार्यक्षेत्र
workspaces-created-the-workspace = { $name } कार्यक्षेत्र बनाया
workspaces-search-workspaces = कार्यस्थान खोजें
workspaces-no-workspaces-yet-create-one-to = अभी कोई कार्यक्षेत्र नहीं. भंडार समूह के लिए एक बनाएँ.
workspaces-no-workspaces-match-this-search = इस खोज के साथ कोई कार्यस्थान मेल नहीं खाता.

workspaces-repository-count =
    { $count ->
        [one] { $count } रिपॉज़िटरी
       *[other] { $count } रिपॉज़िटरी
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } रिपॉज़िटरी · { $missing } गायब
       *[other] { $count } रिपॉज़िटरी · { $missing } गायब
    }

workspaces-delete-workspace = कार्यस्थान मिटाएँ
workspaces-export-workspace = कार्यक्षेत्र निर्यात करें
workspaces-edit-workspace = कार्यक्षेत्र संपादित करें
workspaces-edit-the-workspace-name-and = कार्यक्षेत्र का नाम और रंग बदलें
workspaces-save-changes = परिवर्तन सहेजें
workspaces-concurrent-edit = किसी अन्य विंडो में प्रोफ़ाइल या कार्यस्थानों की सूची बदल गई है। मौजूदा कार्यस्थान जाँचें और फिर से कोशिश करें।
workspaces-updated-the-workspace = { $name } कार्यक्षेत्र अपडेट किया
workspaces-this-workspace = इस कार्यस्थान को
workspaces-delete-the-workspace = { $name } कार्यक्षेत्र मिटाएँ?
workspaces-its-repositories-stay-on-disk-only = इसके भंडार डिस्क पर रहते हैं. सिर्फ कार्यक्षेत्र हटाया जाता है.
workspaces-cancel = रद्द करें
workspaces-select-a-workspace-to-see-its = इसके भंडार तथा क्रियाओं को देखने के लिए कार्यस्थान चुनें.
workspaces-workspace-name = कार्यक्षेत्र नाम
workspaces-open-or-clone-some-repositories-first = पहले कुछ भंडार खोलें या क्लोन करें, या उन्हें कार्यक्षेत्र डैशबोर्ड से जोड़ें.
workspaces-repositories = रिपॉज़िटरी
workspaces-clear = साफ करें
workspaces-select-all = सभी चुनें
workspaces-create-workspace = कार्यक्षेत्र बनाएँ
