repo-base-version = आधार संस्करण
repo-common-ancestor = सामान्य पूर्वज
repo-copy-base-version = आधार संस्करण की नक़ल करें
repo-the-base-file-is-empty = आधार फ़ाइल खाली है.
repo-review-this-encoding-before-saving = सहेजना से पहले इस एनकोडिंग की समीक्षा करें
repo-some-original-bytes-could-not-be = कुछ मूल बाइट्स को डिकोड नहीं किया जा सका। उन्हें संरक्षित करने के लिए सही रिपॉज़िटरी एन्कोडिंग चुनें। इस आउटपुट को UTF-8 में बदलने से प्रदर्शित पाठ बच जाता है और अपठनीय बाइट्स को बदल सकता है।
repo-convert-output-to-utf-8 = आउटपुट को UTF-8 में बदलें
repo-saved-conflict-markers-remain-to-resolve = { $file } सहेजा; संघर्ष चिह्न हल करने के लिए शेष है
repo-save-this-file-as-utf-8 = इस फ़ाइल को UTF-8 के रूप में सहेजें?
repo-the-current-encoding-cannot-preserve-all = वर्तमान एन्कोडिंग सभी वर्णों को संरक्षित नहीं कर सकती। मूल फ़ाइल अपरिवर्तित है। बाइट-ऑर्डर मार्क के साथ इसे UTF-8 में बदलें?
repo-save-as-utf-8 = UTF-8 के रूप में सहेजें
repo-loading-conflict = संघर्ष लोड हो रहा है…
repo-keep-deletion = विलोपन बनाए रखें
repo-keep-modified-file = परिवर्धित फ़ाइल रखे रहें
repo-take-current = वर्तमान संस्करण चुनें ({ $branch })
repo-take-incoming = आने वाला संस्करण चुनें ({ $branch })
repo-keep-current = वर्तमान संस्करण रखें
repo-keep-incoming = आने वाला संस्करण रखें
repo-previous-conflict = पिछला विरोधाभास
repo-next-conflict = अगला संघर्ष
repo-conflict-of = { $total } में से { $current } का संघर्ष
repo-next-unresolved-file = अगली हल नहीं हुई फ़ाइल
repo-hide-base = आधार छुपाएँ
repo-show-base = आधार दिखाएँ
repo-inspect-the-common-ancestor-from-gits = Git के संघर्ष निर्देशिका से सामान्य पूर्वज की जांच करें
repo-no-base-added-on-both-sides = कोई आधार नहीं · दोनों तरफ जोड़ा गया
repo-no-base-version = कोई बेस संस्करण नहीं
repo-base-preview-unavailable-for-binary-conflicts = बाइनरी कॉन्फ्लिक्ट के लिए बेस प्रीव्यू अनुपलब्ध है

repo-files-left =
    { $count ->
        [one] { $count } फ़ाइल बायाँ
       *[other] { $count } फ़ाइलें बाकी
    }

repo-deleted-in-modified-in = { $deleted } में हटाया गया, { $modified } में संशोधित किया गया।
repo-this-is-a-binary-file-so = यह बाइनरी फ़ाइल है, इसलिए इसके पंक्तियों को यहाँ मिलाया नहीं जा सकता है. चुनें कि कौन सा संस्करण रखना है वर्तमान या आने वाले को लेना.
repo-this-file-has-no-conflict-markers = इस फ़ाइल में कोई विरोधाभास चिह्न नहीं है. चुनें कि कौन सा संस्करण रखना है, या इसे फ़ाइल सूची से हल किया चिह्नित करें.
repo-take-all = सब ले लो
repo-no-lines-on-this-side = (इस ओर कोई पंक्ति नहीं)
repo-take-this-line = इस लकीर को ले
repo-conflict-markers-remain = संघर्ष मार्कर बने रहते हैं

repo-conflicts-left =
    { $count ->
        [one] { $count } संघर्ष बायाँ
       *[other] { $count } संघर्ष बाएँ
    }

repo-edited-by-hand = मैन्युअल रूप से संपादित
repo-all-conflicts-decided = सभी संघर्षों का समाधान
repo-output = आउटपुट
repo-create-conflict-chunks = संघर्ष चंक्स बनाएँ
repo-save-output = आउटपुट सहेजें
repo-type-in-the-output-directly = आउटपुट में सीधे टाइप करें
repo-auto-resolve-with-ai = एआई के साथ स्वचालित रूप से हल करें
repo-resolving = हल कर रहा है…
repo-ask-the-ai-preferences-ai-to = दोनों तरफ से मिलाने के लिए एआई ({ core-ai-settings }) से पूछें; सहेजना से पहले परिणाम जाँचें

repo-ai-confidence =
    { $confidence ->
        [high] उच्च विश्वास
        [medium] मध्यम विश्वास
       *[low] कम विश्वास
    }

repo-the-conflict-or-your-output-changed = आपसी विरोध या आपका आउटपुट बदल गया. पुराना एआई सुझाव लागू नहीं किया गया.
repo-the-output-was-being-saved-so = आउटपुट सहेजा जा रहा था, इसलिए एआई सुझाव लागू नहीं किया गया। सहेजने के बाद फिर से पूछें।
repo-the-update-is-installing-so-the-ai = GitCraft एक अद्यतन संस्थापित कर रहा है, इसलिए AI सुझाव लागू नहीं किया गया था.
repo-ai-suggestion-is-in-the-output = आउटपुट में एआई सुझाव है - इसे देखें, फिर आउटपुट सहेजें
repo-file-history = फ़ाइल इतिहास
repo-close-esc = बंद करें (Esc)
repo-apply-gits-blame-ignore-lists-including = Git के दोष नज़रअंदाज़ सूची लागू करें, .git-blame-ignore-revs सहित जब मौजूद हो
repo-ignore-revisions = संशोधनों को नज़रअंदाज़ करें
repo-blame = ब्लेम
repo-history = इतिहास
repo-could-not-load-file-history = फ़ाइल इतिहास लोड नहीं कर सका: { $error }
repo-retry = पुनः प्रयास करें
repo-loading-history = इतिहास लोड कर रहा है…
repo-no-commits-touch-this-file = इस फ़ाइल को कोई कमिट नहीं छूता.
repo-working-folder-current = कार्यशील फ़ोल्डर (मौजूदा)
repo-copied-from = से कॉपी किया गया
repo-renamed-from = इससे नाम बदल दिया गया
repo-path-then = पथ तब: { $path }
repo-double-click-to-view-on-the = ग्राफ पर देखने के लिए दोहरा क्लिक करें

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    ग्राफ पर देखने के लिए दोहरा क्लिक करें

repo-load-older-history = पुराना इतिहास लोड करें
repo-loading-older-history = पुराना इतिहास लोड कर रहा है…
repo-retry-older-history = पुराना इतिहास फिर से कोशिश करें
repo-view-on-graph = ग्राफ पर देखें
repo-loading-blame = ब्लेम लोड हो रहा है…
repo-loading-file-history = फ़ाइल इतिहास लोड कर रहा है…
repo-select-a-revision-from-this-files = इस फ़ाइल के लोड किए गए इतिहास से एक संशोधन चुनें ताकि इसका blame देखा जा सके।
repo-this-commit-is-outside-the-loaded = यह कमिट लोड ग्राफ या इसके मौजूदा फ़िल्टर के बाहर है. फ़ाइल इतिहास अभी भी खुला है.
repo-loading = लोड हो रहा है…
repo-this-file-exceeds-the-preview-limit = यह फ़ाइल पूर्वावलोकन सीमा से अधिक है. इसे जाँचने के लिए बाहरी संपादक में खोलें.
repo-binary-file = द्विचर फ़ाइल

repo-blame-line-count =
    { $count ->
        [one] { $count } पंक्ति
       *[other] { $count } पंक्तियाँ
    }

repo-copy-file-text = फ़ाइल पाठ की नक़ल लें
repo-you = आप
repo-blame-uncommitted = अनकमीटेड

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    ग्राफ पर देखने के लिए क्लिक करें

repo-not-committed-yet = अभी तक कमिट नहीं किया गया
repo-blame-revision-actions = ब्लेम रिविज़न क्रियाएँ
repo-view-previous-revision = पिछला संशोधन देखें
repo-no-previous-revision = कोई पिछला संशोधन नहीं
repo-view-originating-commit = आरम्भिक कमिट देखें
repo-copy-commit-sha = कॉपी कमिट SHA
repo-detached = डिटैच्ड { $sha }
repo-no-remote = कोई रिमोट नहीं
repo-last-fetch-failed = अंतिम फ़ेच विफल
repo-auto-fetch-off = ऑटो-फ़ेच बंद करें
repo-fetch-pending = लंबित फ़ेच करें
repo-fetch-overdue = अतिदेय फ़ेच करें
repo-fetched-recently = हाल ही में फ़ेच किया गया
repo-local-work = स्थानीय वर्क
repo-reviews = समीक्षा
repo-open-a-repository-to-see-its = अपने वर्किंग बदलावों, वर्कट्री और फ़ेच स्थिति को देखने के लिए एक रिपॉज़िटरी खोलें।
repo-open-a-repository = भंडार खोलें
repo-filter-repositories-or-branches = फ़िल्टर भंडार या शाखाएँ
repo-no-open-repositories-match-this-filter = इस फ़िल्टर से कोई खुले भंडार मेल नहीं खाते.
repo-open-a-git-repository = एक Git रिपॉज़िटरी खोलें
repo-merge-in-progress = मिलाएं प्रगति में
repo-rebase-in-progress = रीबेस प्रगति में
repo-cherry-pick-in-progress = चेरी-पिक प्रगति पर है
repo-revert-in-progress = रीवर्ट प्रगति पर है
repo-git-operation-in-progress = Git ऑपरेशन प्रगति पर है
repo-repository-unavailable = भंडार अनुपलब्ध
repo-repository-unavailable-showing-last-known-detail = रिपॉज़िटरी अनुपलब्ध है। अंतिम ज्ञात विवरण दिखा रहा है।
repo-working-tree-clean = वर्किंग ट्री साफ
repo-staged-and-unstaged = स्टेज की गई { $staged } · स्टेज नहीं की गई { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } लिंक किया गया वर्कट्री
       *[other] { $count } लिंक किए गए वर्कट्री
    }

repo-last-successful-fetch = अंतिम सफल फ़ेच { $time }
repo-repository-details-pending = भंडार विवरण अपेक्षित
repo-open-working-changes = कार्यशील परिवर्तन खोलें
repo-open-working-changes-for = { $repository } के लिए कार्यशील परिवर्तन खोलें
repo-there-are-no-commits-to-rebase = रीबेस करने के लिए कोई कमिट नहीं हैं।
repo-some-selected-commits-are-no-longer = कुछ चयनित कमिट अब ग्राफ में नहीं हैं. उन्हें फिर से चुनें.
repo-cherry-pick-a-merge-commit-individually = मर्ज कमिट को व्यक्तिगत रूप से चERRY-पिक करें ताकि तुलना करने के लिए पैरेंट चुनें।
repo-no-commits-to-review = समीक्षा के लिए कोई कमिट नहीं
repo-and-more = और { $count } और.

repo-merge-commits-excluded =
    पैरेंट चुनने के लिए मर्ज कमिट को व्यक्तिगत रूप से चERRY-पिक करने की आवश्यकता है। अन्य चयनित कमिट्स की समीक्षा करें?

    योजना से बाहर
    { $names }

repo-review-commits =
    { $count ->
        [one] समीक्षा { $count } कमिट
       *[other] समीक्षा { $count } कमिट
    }

repo-review-selected-commits = चयनित कमिट की समीक्षा करें

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] नाम बदलना इस कमिट की आईडी को बदलता है. सहेजना से पहले संदेश की समीक्षा करें. आप इसे पूर्ववत करें के साथ पूर्ववत कर सकते हैं.
        [one] नाम बदलने से इस कमिट की आईडी और { $newer } नए कमिट की आइडी बदल जाती है. सहेजना से पहले संदेश की समीक्षा करें. आप इसे पूर्ववत करने के लिए पूर्ववत करें का प्रयोग कर सकते हैं.
       *[other] नाम बदलने से इस कमिट की आईडी और { $newer } नए कमिट की आइडी बदल जाती है. सहेजना से पहले संदेश की समीक्षा करें. आप इसे पूर्ववत करने के लिए पूर्ववत करें का प्रयोग कर सकते हैं.
    }

repo-commit-message-first-line-is-the = कमिट संदेश (पहली पंक्ति सारांश है)
repo-rename-commit = कमिट का नाम बदलें

repo-drop-commits-confirm =
    { $count ->
        [one] क्या आप वाक़ई { $count } कमिट को ड्रॉप करना चाहते हैं?
       *[other] क्या आप वाक़ई { $count } कमिट को मिटाना चाहते हैं?
    }

repo-pick-commits-next-to-each-other =  चेकआउट शाखा पर एक दूसरे के पास कमिट चुनें उन्हें स्क्वाश करने के लिए।
repo-pick-commits-next-to-each-other-2 = उन्हें स्क्वैश करने के लिए एक दूसरे के बगल में कमिट चुनें।
repo-there-is-no-older-commit-to = स्क्वैश करने के लिए कोई पुराना कमिट नहीं है।
repo-pick = चुनें
repo-reword = पुन: शब्द दें
repo-squash = स्क्वाश
repo-fixup = फिक्सअप
repo-edit = संपादन
repo-drop = गिराएँ
repo-interactive-cherry-pick = इंटरैक्टिव चेरी पिक
repo-interactive-rebase = इंटरएक्टिव रीबेस

repo-cherry-picking-commits-onto =
    { $count ->
        [one] चेरी { $onto } पर { $count } कमिट चुन रहा है
       *[other] चेरी { $count } कमिट को { $onto } पर चुन रहा है
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] { $count } कमिट को { $onto } पर रीबेस किया जा रहा है
       *[other] { $count } कमिट को { $onto } पर रीबेस किया जा रहा है
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] { $count } कमिट को इतिहास की शुरुआत पर रीबेस करना
       *[other] { $count } कमिट्स को इतिहास की शुरुआत पर रीबेस करना
    }

repo-cancel-esc = रद्द (Esc)
repo-newest-at-the-top-drag-rows = सबसे नया ऊपर. पंक्तियों को खींच कर या Ctrl+↑ ↓ का प्रयोग करके पुनः अनुक्रमित करें. स्क्वाश संदेशों को जोड़ता है, फिक्सअप पहले संदेश को रखता है, और संपादन परिवर्तनों के लिए ठहरता है.
repo-skip-checks-that-git-allows-rewording = उन जाँचों को छोड़ें जिन्हें Git रीवording से बायपास करने की अनुमति देता है
repo-move-down-ctrl = नीचे जाएँ (Ctrl+↓)
repo-move-up-ctrl = ऊपर जाएँ (Ctrl+↑)
repo-finish-editing-the-message-first = संदेश संपादन पहले पूरा करें
repo-run-after-this-commit = इस कमिट के बाद चलाएँ
repo-optional-shell-command = वैकल्पिक शेल कमांड
repo-run = { $command } चलाएं
repo-update-message = संदेश अद्यतन करें
repo-cancel = रद्द करें
repo-start-cherry-pick = चेरी पिक शुरू करें
repo-start-rebase = रीबेस प्रारंभ करें
repo-cancel-cherry-pick = चेरी पिक रद्द करें
repo-cancel-rebase = रीबेस रद्द करें
repo-reset = रीसेट
repo-autosquash = ऑटोस्क्वैश

repo-commits-kept =
    { $total ->
        [one] { $total } में से { $kept } कमिट रखा गया
       *[other] { $total } में से { $kept } कमिट बनाए गए
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $total } में से { $kept } कमिट रखा गया · पहला कमिट चुना जाएगा क्योंकि उसे मिलाने के लिए कोई पिछला कमिट नहीं है
       *[other] { $total } में से { $kept } कमिट बनाए रखा गया · पहला कमिट चुना जाएगा क्योंकि इसके साथ जोड़ने के लिए कोई पहले का कमिट नहीं है
    }

repo-failed-at = { $name } { $time } पर विफल रहा।
repo-last-succeeded-at = { $name } अंतिम बार { $time } पर सफल रहा।
repo-fetch = फ़ेच { $remote }
repo-fetch-all = सभी फ़ेच करें
repo-no-matching-fetch-recorded-in-this = इस GitCraft सत्र में कोई मेल खाता फेच रिकॉर्ड नहीं है.
repo-create-branch = ब्रांच बनाएँ
repo-rename-branch = शाखा का नाम बदलें
repo-delete-branch = शाखा मिटाएँ
repo-checkout = चेकआउट करें
repo-set-upstream = अपस्ट्रीम सेट करें
repo-fetch-2 = फ़ेच
repo-pull = पुल
repo-push = पुश
repo-merge = मर्ज
repo-abort-merge = सम्मिलित करना छोड़ें
repo-rebase = रीबेस
repo-commit = कमिट
repo-pop-stash = Stash pop
repo-apply-stash = स्टैश लागू करें
repo-create-branch-from-stash = स्टैश से ब्रांच बनाएं
repo-discard-changes = परिवर्तनों को नज़रअंदाज़ करें
repo-delete-file = फ़ाइल मिटाएँ
repo-download-lfs-object = LFS वस्तु डाउनलोड करें
repo-restore-lfs-working-file = LFS कार्यशील फ़ाइल बहाल करें
repo-update-submodule-url = सबमॉड्यूल URL अपडेट करें
repo-git-operation = Git ऑपरेशन
repo-staging = स्टेजिंग…
repo-staging-all-changes = सभी परिवर्तनों को स्टेज करें…
repo-unstaging = अनस्टेजिंग…
repo-unstaging-all-changes = सभी परिवर्तनों को अनस्टेजिंग…
repo-updating = अद्यतन कर रहा है…
repo-fetching = फ़ेचिंग…
repo-fetching-history = इतिहास ला रहा है…
repo-pulling = पुल कर रहे हैं…
repo-pushing = पुश कर रहे हैं…
repo-pushing-tag = टैग पुश करें…
repo-deleting-remote-tag = रिमोट टैग मिटा रहे…
repo-committing = कमिट कर रहा है…
repo-checking-out = चेक आउट कर रहा है…
repo-checking-out-remote-branch = रिमोट शाखा जाँच रहा है…
repo-merging = मर्ज कर रहा है…
repo-rebasing = रीबेस कर रहा है…
repo-downloading-lfs-object = LFS वस्तु डाउनलोड कर रहा है…
repo-restoring-lfs-working-file = LFS कार्यशील फ़ाइल बहाल कर रहा है…
repo-stashing = स्टैश करें…
repo-working = काम कर रहा है…
repo-the-repository-read-stopped-unexpectedly = रिपॉज़िटरी पढ़ना अप्रत्याशित रूप से बंद हो गया।
repo-gitcraft-stopped-receiving-file-change-events = GitCraft ने तंत्र से फ़ाइल परिवर्तन घटनाओं को प्राप्त करना बंद कर दिया है, इसलिए इसके बाहर किए गए परिवर्तन तब तक दिखाई नहीं देंगे जब तक आप ताज़ा नहीं करते: { $error }
repo-changes-made-outside-gitcraft-wont-show = GitCraft के बाहर किए गए परिवर्तन तब तक दिखाई नहीं देंगे जब तक आप ताज़ा नहीं करते: { $error }
repo-the-repository-is-no-longer-open = भंडार अब खुला नहीं है.
repo-choose-what-to-do-with-your = { $target } को चेकआउट करने से पहले अपने अनकमिट किए गए परिवर्तनों के साथ क्या करना है यह चुनें.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    बदलाव लाएँ: संगत संपादन को आगे बढ़ाएँ और स्टेज की गई फ़ाइलों को स्टेज की गई रखें।

repo-checkout-stash-and-commit =
    { "" }

    स्टैश: स्टेज की गई, स्टेज नहीं की गई और अनट्रैक्ड कार्य को एक नाम वाले स्टैश में सहेजें।

    पहले कमिट करें: वर्तमान ब्रांच पर रहें और कमिट पैनल खोलें।

repo-checkout-discard-details =
    { "" }

    हटाएँ: पुष्टि करने के बाद अनकमित परिवर्तनों को साफ़ करें।

repo-local-changes-block-checkout = स्थानीय परिवर्तन ब्लॉक चेकआउट
repo-switch-with-uncommitted-changes = अ- कमिट परिवर्तनों के साथ स्विच करें?
repo-bring-changes = परिवर्तन लाएँ
repo-stash-and-continue = स्टैश करें और जारी रखें
repo-stash-and-switch = स्टैश करें और स्विच करें
repo-commit-first = पहले कमिट करें
repo-discard-and-switch = त्यागें और स्विच करें
repo-discard-changes-and-switch = परिवर्तनों को छोड़ें और स्विच करें?
repo-staged-unstaged-and-untracked-changes-will = स्टेज की गई, स्टेज नहीं की गई और अनट्रैक्ड परिवर्तनों को { $target } चेकआउट करने से पहले हटा दिया जाएगा। GitCraft एक रिकवरी बैकअप रखता है।
repo-pull-integrates-changes-from-your-configured = { " " }पुल आपके कॉन्फ़िगर किए गए अपस्ट्रीम से परिवर्तनों को एकीकृत करता है और पहले स्थानीय संपादन को स्टैश करने के लिए कह सकता है।

repo-the-remote-branch-has-commits-you =
    रिमोट ब्रांच में ऐसे कमिट हैं जो आपके पास नहीं हैं। नवीनतम संदर्भों की समीक्षा के लिए { $remote } फ़ेच करें।{ $pull }

    फोर्स पुश { $branch } को { $remote }/{ $destination } पर भेजता है, जो समीक्षा किए गए रिमोट टिप को बदल देता है। यदि रिमोट में फिर से परिवर्तन होते हैं तो Git अपडेट से मना कर देता है।

repo-push-rejected = पुश अस्वीकृत
repo-fetch-remote = रिमोट फ़ेच करें
repo-force-push = बलपूर्वक पुश करें
repo-no-remote-to-push-to = पुश करने के लिए कोई रिमोट नहीं
repo-this-repository-has-no-remote-to = इस रिपॉज़िटरी को पुश करने के लिए कोई रिमोट नहीं है। क्या आप एक जोड़ना चाहेंगे? एक मौजूदा URL कनेक्ट करें या एक कनेक्टेड होस्टिंग खाते पर एक रिपॉज़िटरी बनाएं।
repo-add-remote = रिमोट जोड़ें
repo-update-push-destination = पुश गंतव्य अद्यतन करें
repo-the-remote-or-push-destination-needs = रिमोट या पुश गंतव्य की एक नई समीक्षा की आवश्यकता है। रिमोट को फ़ेच करें, गंतव्य और उसके नवीनतम कमिट्स की जाँच करें, फिर नई स्थिति की समीक्षा के लिए पुश को पुनः प्रयास करें। यदि वे एकीकरण को रोकते हैं तो पुल आपको अस्थायी रूप से स्थानीय संपादन को स्टैश करने के बारे में मार्गदर्शन कर सकता है।
repo-fetch-remotes = रिमोट फ़ेच करें
repo-remote-rejected-the-push = रिमोट ने पुश को अस्वीकार किया

repo-review-the-servers-reason-and-use =
    सर्वर के कारण की समीक्षा करें और एक स्वीकार्य गंतव्य का उपयोग करें या फिर से कोशिश करने से पहले निर्दिष्ट आवश्यकता को हल करें.

    { $details }

repo-open-terminal = टर्मिनल खोलें
repo-local-changes-block-the-pull = लोकल बदलाव पुल को रोकते हैं
repo-stash-and-pull = स्टैश और पुल
repo-ssh-found-a-different-key-than = SSH ने इस होस्ट के लिए सहेजे गए से अलग कुंजी पाई. सर्वर प्रशासक से नए फिंगरप्रिंट की पुष्टि के लिए पूछें. एक बार सत्यापित हो जाने पर, अपने SSH known_hosts फ़ाइल में होस्ट की प्रविष्टि को अद्यतन करें और Git कमांड को फिर से कोशिश करें.
repo-ssh-could-not-verify-the-servers = SSH सर्वर की पहचान सत्यापित नहीं कर सका. अपने होस्ट या सर्वर प्रशासक के साथ अपेक्षित फिंगरप्रिंट को जाँचें. टर्मिनल में Git कमांड को फिर से कोशिश करें और कुंजी को स्वीकार करें केवल यदि इसका प्रदर्शित फिंगरप्रेंट मेल खाता है.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH द्वारा रिपोर्ट किया गया फिंगरप्रिंट: { $fingerprint }

repo-ssh-host-key-changed = SSH होस्ट कुंजी बदल गया
repo-ssh-host-key-needs-verification = SSH होस्ट कुंजी को सत्यापन की आवश्यकता है

repo-working-in-repositories =
    { $count ->
        [one] { $count } भंडार में कार्यरत…
       *[other] { $count } भंडारों में कार्यरत…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] हटाया गया { $count } .orig बैकअप फ़ाइल
       *[other] हटाया { $count } .orig बैकअप फ़ाइलें
    }

repo-squash-merge-into = स्क्वाश { $branch } को { $into } में मिलाएँ
repo-all = सभी
repo-changes = परिवर्तन
repo-behind = पीछे
repo-missing = गुम
repo-workspace = कार्यस्थान
repo-add-from-hosting-services = होस्टिंग सेवाओं से जोड़ें
repo-close = बंद करें
repo-search-repositories = रिपॉज़िटरी खोजें
repo-clone-with = के साथ क्लोन करें
repo-for-newly-added-repositories = नए जोड़े गए भंडारों के लिए
repo-no-hosting-account-is-connected-connect = कोई होस्ट खाता जुड़ा नहीं है. GitHub, GitLab, Bitbucket या Azure DevOps को प्राथमिकता में जोड़ें इसके भंडार की सूची के लिए.
repo-loading-repositories = भंडार लोड कर रहा है…
repo-no-repositories = कोई रिपॉज़िटरी नहीं।
repo-private = निजी

repo-add-count-repositories =
    { $count ->
        [one] { $count } भंडार जोड़ें
       *[other] { $count } भंडार जोड़ें
    }

repo-clone-after-adding = जोड़ने के बाद क्लोन करें
repo-open-integrations = ओपन इंटीग्रेशन
repo-select-at-least-one-repository = कम से कम एक भंडार चुनें

repo-added-repositories-to-workspace =
    { $count ->
        [one] कार्यस्थान में { $count } भंडार जोड़ा गया
       *[other] कार्यक्षेत्र में { $count } भंडार जोड़े गए
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] यह रिपॉज़िटरी पहले से ही कार्यस्थान में है
       *[other] ये रिपॉज़िटरी पहले से ही कार्यस्थान में हैं
    }

repo-choose-where-to-clone-the-new = चुनें कि नए भंडार को कहाँ क्लोन करें
repo-this-workspace-no-longer-exists = यह कार्यक्षेत्र अब मौजूद नहीं है.
repo-change-workspace-colour = कार्यक्षेत्र रंग बदलें
repo-workspace-colour = वर्कस्पेस रंग
repo-colour = रंग { $number }
repo-export = निर्यात
repo-save-this-workspace-as-a-file = इस कार्यस्थान को साझा करने या बैकअप करने के लिए फ़ाइल के रूप में सहेजें
repo-add-a-folder-a-remote-url = एक फ़ोल्डर, एक रिमोट URL या एक होस्टेड रिपॉज़िटरी जोड़ें
repo-add-repositories = भंडार जोड़ें

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } कॉन्फ्लिक्ट
               *[other] { $count } कॉन्फ्लिक्ट
            }
        [changes] { $count } के साथ परिवर्तन
        [behind] { $count } पीछे
       *[missing] { $count } गायब
    }

repo-read-branch-and-working-copy-status = शाखा और कार्यशील प्रतिलिपि स्थिति फिर से पढ़ें
repo-refresh = रीफ़्रेश करें
repo-fetch-every-cloned-repository = हर क्लोन की गई रिपॉज़िटरी फ़ेच करें
repo-pull-all = सभी पुल करें
repo-pull-every-cloned-repository = हर क्लोन की गई रिपॉज़िटरी पुल करें
repo-open-all = सभी खोलें
repo-open-every-cloned-repository-in-tabs = टैब में प्रत्येक क्लोन भंडार खोलें
repo-clone-missing = क्लोन गुम है
repo-clone-the-missing-repositories-that-have = गुम भंडार जिनमें सहेजा गया दूरस्थ है उन्हें क्लोन करें
repo-this-workspace-has-no-repositories-yet = इस वर्कस्पेस में अभी तक कोई रिपॉज़िटरी नहीं है। एक फ़ोल्डर या एक रिमोट URL जोड़ें।
repo-no-repositories-to-show = दिखाने के लिए कोई भंडार नहीं.
repo-no-repositories-match-this-search-or = इस खोज या फ़िल्टर के साथ कोई भंडार मेल नहीं खाता.
repo-choose-where-to-clone-the-missing = खोए गए भंडार को क्लोन करने के लिए चुनें
repo-removed-the-repository-from-the-workspace = कार्यस्थान से भंडार हटाया
repo-choose-where-to-clone-the-repository = भंडार को क्लोन करने के लिए चुनें
repo-choose-the-repository-folder = भंडार फ़ोल्डर चुनें
repo-export-workspace = कार्यक्षेत्र निर्यात करें
repo-gitcraft-workspace = GitCraft कार्यक्षेत्र
repo-could-not-write-the-workspace = कार्यक्षेत्र लिख नहीं सका: { $error }
repo-exported-the-workspace-to = कार्यक्षेत्र को { $file } में निर्यात किया
repo-choose-a-gitcraft-workspace-file = एक GitCraft कार्यस्थान फ़ाइल चुनें

repo-imported-repositories-into =
    { $count ->
        [one] { $name } में { $count } भंडार आयात किया
       *[other] { $name } में { $count } भंडार आयातित
    }

repo-remote-url = रिमोट URL
repo-local-folder = स्थानीय फ़ोल्डर
repo-add-a-local-folder-a-remote = स्थानीय फ़ोल्डर जोड़ें, बाद में क्लोन करने के लिए दूरस्थ URL, या GitCraft में पहले से ही खुले भंडार.
repo-browse-hosted-repositories = होस्ट्ड भंडार ब्राउज़ करें…
repo-add = जोड़ें
repo-enter-a-repository-url-or-path = कमांड विकल्पों के बिना एक रिपॉज़िटरी URL या पथ दर्ज करें
repo-is-not-a-git-repository = { $folder } एक Git भंडार नहीं है
repo-choose-a-folder-enter-a-remote = फ़ोल्डर चुनें, दूरस्थ प्रविष्ट करें, या भंडार चुनें
repo-choose-a-repository-to-add = जोड़ने के लिए भंडार चुनें
repo-no-missing-repository-has-a-saved = कोई गुम भंडार में सहेजा गया दूरस्थ नहीं है. मौजूदा फ़ोल्डर को जोड़ने के लिए खोजें... का उपयोग करें.
repo-every-repository-in-this-workspace-is = इस कार्यस्थान में हर भंडार पहले से ही इस मशीन पर है

repo-cloning-repositories =
    { $count ->
        [one] क्लोन { $count } भंडार…
       *[other] { $count } भंडार का क्लोन बनाया जा रहा है…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $total } भंडार में से { $count } क्लोन किया गया, लेकिन कार्यक्षेत्र तब से बदल गया है. क्लोन: { $locations }
       *[other] { $total } भंडारों में से { $count } क्लोन किया गया, लेकिन कार्यक्षेत्र तब से बदल गया है. क्लोन: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] { $total } भंडार में से { $count } क्लोन किया गया
       *[other] { $total } भंडारों में से { $count } क्लोन किए गए
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] { $total } में से { $count } रिपॉज़िटरी क्लोन की। { $errors }
       *[other] { $total } में से { $count } रिपॉज़िटरी क्लोन की। { $errors }
    }

repo-has-a-different-origin = { $folder } एक अलग मूल है ({ $remote })
repo-linked = लिंक्ड { $name }
repo-not-cloned = क्लोन नहीं किया गया
repo-folder-not-found = फ़ोल्डर नहीं मिला
repo-checking = जाँच करना…

repo-double-click-to-open =
    { $remote }
    { $path }
    खोलने के लिए दोहरा क्लिक करें

repo-double-click-to-open-2 =
    { $subtitle }
    खोलने के लिए दोहरा क्लिक करें

repo-open-repository = रिपॉज़िटरी खोलें
repo-fetch-repository = रिपॉज़िटरी फ़ेच करें
repo-pull-repository = रिपॉज़िटरी पुल करें
repo-open-in-file-manager = फ़ाइल प्रबंधक में खोलें
repo-remove-from-workspace = कार्यस्थान से हटाएँ
repo-clone-this-repository = इस भंडार का क्लोन बनाएँ
repo-clone = क्लोन करें
repo-use-a-folder-that-already-has = एक फ़ोल्डर का उपयोग करें जिसमें पहले से ही यह भंडार है
repo-locate = खोजें…
repo-unavailable = अनुपलब्ध
repo-conflicts = विरोधाभास
repo-clean = कोई बदलाव नहीं
repo-undo-pick = समाधान पूर्ववत करें
repo-redo-pick = समाधान पुनः करें
repo-next-unpicked = अगला हल न हुआ ब्लॉक
repo-search-output = आउटपुट में ढूंढें
repo-confirm-output-link = कॉन्फ्लिक्ट आउटपुट से इस लिंक को अपने ब्राउज़र में खोलें?
