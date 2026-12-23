core-git-the-branch-commit-or-push-destination = रिमोट को जाँचने के दौरान शाखा, कमिट या पुश गंतव्य बदल गया.
core-git-force-push-requires-a-local-branch = फ़ोर्स पुश के लिए एक लोकल ब्रांच आवश्यक है।
core-git-the-current-branch-is-no-longer = वर्तमान शाखा अब उपलब्ध नहीं है.
core-git-set-a-single-push-destination-for = एक पुश को बाध्य करने से पहले इस शाखा के लिए एक पुश गंतव्य सेट करें.
core-git-this-push-mapping-requires-an-explicit = फोर्स पुश से पहले इस पुश मैपिंग के लिए एक स्पष्ट गंतव्य की आवश्यकता है।
core-git-the-push-destination-could-not-be = पुश गंतव्य हल नहीं किया जा सका.
core-git-force-push-requires-a-branch-destination = फोर्स पुश के लिए एक ब्रांच गंतव्य की आवश्यकता है।
core-git-force-push-requires-one-explicitly-reviewed = फोर्स पुश के लिए एक स्पष्ट रूप से समीक्षा किए गए पुश URL की आवश्यकता है।

core-git-enter-a-name =
    { $kind ->
        [branch] शाखा नाम भरें.
       *[tag] टैग नाम भरें.
    }

core-git-unknown-git-reference-type = अज्ञात Git संदर्भ प्रकार।

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] एक वैध ब्रांच नाम दर्ज करें। Git लीडिंग डैश और कुछ वर्णों को आरक्षित करता है।
       *[tag] एक वैध टैग नाम दर्ज करें। Git लीडिंग डैश और कुछ वर्णों को आरक्षित करता है।
    }

core-git-no-local-changes-to-save = सहेजना कोई स्थानीय परिवर्तन नहीं
core-git-there-are-no-changes-to-discard = हटाने के लिए कोई परिवर्तन नहीं हैं।
core-git-resolve-the-conflicts-in-working-changes = वर्किंग चेंजेस में संघर्षों को हल करें। स्टैश रखा गया था।
core-git-pulled-successfully-but-reapplying-your-local = सफलतापूर्वक निकाला गया, लेकिन आपके स्थानीय परिवर्तनों को फिर से लागू करने से संघर्ष हुआ.
core-git-checkout-and-restore-stashed-changes = { $to } पर चेकआउट करें और स्टैश किए गए परिवर्तनों को पुनर्स्थापित करें।
core-git-undo-checkout = चेकआउट { $to }
core-git-create-branch = शाखा { $name } बनाएँ
core-git-delete-branch = शाखा { $name } मिटाएँ
core-git-undo-rename-branch = { $from } से { $to } का नाम बदलें
core-git-create-tag = टैग { $name } बनाएँ
core-git-undo-reset = रीसेट
core-git-delete-tag = टैग { $name } मिटाएँ
core-git-discard-changes = परिवर्तनों को छोड़ें
core-git-undo-history-exceeds-the-storage-limit = अनडू इतिहास स्टोरेज सीमा से अधिक है।
core-git-undo-history-is-not-a-regular-file = पूर्ववत इतिहास एक नियमित फ़ाइल नहीं है.
core-git-invalid-undo-storage-path = अमान्य अनडू स्टोरेज पथ।
core-git-operation-branch = ब्रांच
core-git-operation-checkout = चेकआउट करें
core-git-operation-cherry-pick = चेरी-पिक
core-git-operation-commit = कमिट
core-git-operation-configuration = कॉन्फ़िगरेशन
core-git-operation-fetch = फ़ेच
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = निरीक्षण करें
core-git-operation-merge = मर्ज
core-git-operation-other = अन्य
core-git-operation-patch = पैच
core-git-operation-pull = पुल
core-git-operation-push = पुश
core-git-operation-rebase = रीबेस
core-git-operation-remote = रिमोट
core-git-operation-repository-setup = भंडार सेटअप
core-git-operation-revert = रीवर्ट करें
core-git-operation-stage = स्टेज करें
core-git-operation-stash = स्टैश
core-git-operation-submodule = सब- मॉड्यूल
core-git-operation-tag = टैग
core-git-operation-undo = पूर्ववत करें
core-git-operation-working-changes = कार्यशील परिवर्तन
core-git-operation-worktree = वर्कट्री
core-git-save-undo-history = पूर्ववत इतिहास सहेजें
core-git-cancelled = रद्द किया गया
core-git-finish-or-abort-the-current-merge = स्टैश करने से पहले वर्तमान मर्ज, रीबेस या रीप्ले को समाप्त करें या रद्द करें। इसकी संघर्ष स्थिति रखी गई थी।
core-git-choose-how-to-handle-your-uncommitted = चेकआउट से पहले अपने अनकमित परिवर्तनों को संभालने का तरीका चुनें।

core-git-could-not-save-local-changes-in =
    स्टैश में स्थानीय परिवर्तनों को सहेजा नहीं जा सका।

    { $message }

core-git-could-not-verify-the-stash-git = स्टैश Git द्वारा बनाई गई सत्यापित नहीं हो सकी। स्विच करने से पहले स्टैश की समीक्षा करें।
core-git-your-local-changes-are-saved-in = आपके स्थानीय परिवर्तन स्टैश { $name } में सहेजे गए हैं।
core-git-is-no-longer-available-refresh-the = { $ref_name } अब उपलब्ध नहीं है. भंडार को ताज़ा करें तथा फिर कोशिश करें.
core-git-squashed-review-and-commit-the-staged = स्क्वैश किया गया { $ref_name }; स्टेज की गई परिवर्तनों की समीक्षा करें और कमिट करें।
core-git-merged = मर्ज किया गया { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = चेकआउट लक्ष्य अनुपलब्ध है। रिपॉज़िटरी को रीफ़्रेश करें और पुनः प्रयास करें।
core-git-already-checked-out = पहले से ही बाहर चेक { $target }
core-git-changes-before-checking-out = चेकआउट से पहले परिवर्तन { $target }
core-git-checked-out = बाहर चेक { $target }

core-git-local-changes-block-this-checkout =
    स्थानीय परिवर्तन इस चेकआउट को रोकते हैं.

    { $message }

core-git-that-remote-branch-is-no-longer = वह दूरस्थ शाखा अब उपलब्ध नहीं है. भंडार को ताज़ा करें और फिर कोशिश करें.
core-git-local-branch-does-not-track-create = स्थानीय शाखा '{ $local }' '{ $remote_branch }' को ट्रैक नहीं करता है. चयनित दूरस्थ कमिट से अलग नामित स्थानीय शाखा बनाएँ, या इसे बाहर चेक करने से पहले स्पष्ट रूप से इसका अपस्ट्रीम बदलें.
core-git-changes-before-checking-out-2 = चेकआउट से पहले परिवर्तन { $remote_branch }
core-git-the-local-branch-changed-during-checkout = स्थानीय शाखा चेकआउट के दौरान बदल गई. ताज़ा करें और फिर कोशिश करें.

core-git-the-local-branch-is-checked-out =
    { $error }

    स्थानीय ब्रांच { $local } चेक आउट की गई है।

core-git-the-local-branch-changed-during-the = स्थानीय शाखा तेजी से आगे बढ़ने के दौरान बदल गया. ताज़ा करें और इसकी वर्तमान स्थिति की समीक्षा करें.
core-git-checked-out-and-fast-forwarded-it = { $local } बाहर चेक और { $remote_branch } के लिए इसे तेजी से आगे बढ़ाया
core-git-fast-forwarded-to = { $local } को { $remote_branch } तक फास्ट-फॉरवर्ड किया गया
core-git-undo-fast-forward = { $branch } को फ़ास्ट-फ़ॉरवर्ड करें
core-git-checked-out-2 = बाहर चेक { $local }
core-git-is-already-up-to-date-with = { $local } पहले से ही { $remote_branch } के साथ अद्यतन है।
core-git-is-ahead-of = { $local } { $remote_branch } से आगे है।
core-git-has-diverged-from-merge-or-rebase = { $local } { $remote_branch } से अलग हो गया है. इनको मिलाने के लिए मिलाएं या रीबेस करें.
core-git-checked-out-3 = चेकआउट { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } चेकआउट के दौरान बदल गया, इसलिए { $local } को इससे लिंक नहीं किया गया. इसे लिंक करने के लिए इसे फिर से चेक करें.
core-git-could-not-be-linked-to = { $message } { $local } को { $remote_branch } से जोड़ा नहीं जा सका: { $detail }
core-git-linked-to = { $local } से { $remote_branch } तक लिंक किया गया. { $message }
core-git-choose-a-parent-of-this-merge = इस मर्ज कमिट (1-{ $count }) के लिए एक पैरेंट चुनें.
core-git-cherry-picked-commit = चेरी चुना कमिट
core-git-reverted-commit = वापस किया गया कमिट
core-git-the-selected-stash-no-longer-exists = चयनित स्टैश अब मौजूद नहीं है। स्टैश सूची को रीफ़्रेश करें और पुनः प्रयास करें।
core-git-staged = स्टेज की गई
core-git-unstaged = स्टेज नहीं की गई
core-git-staged-all-changes = सभी परिवर्तन स्टेज किए गए
core-git-unstaged-all-changes = सभी परिवर्तन स्टेज नहीं किए गए
core-git-the-file-has-no-containing-folder = फ़ाइल में कोई कंटेनिंग फ़ोल्डर नहीं है।
core-git-only-regular-files-inside-the-current = सिर्फ मौजूदा कार्यशील निर्देशिका के भीतर की नियमित फ़ाइलें ही मिटा दी जा सकती हैं.
core-git-this-file-is-no-longer-in = यह फ़ाइल अब कार्यशील परिवर्तनों में नहीं है. इसे मिटाने से पहले ताज़ा करें.
core-git-could-not-delete = { $file } मिटा नहीं सका: { $error }
core-git-deleted-from-the-working-directory = कार्यशील निर्देशिका से { $file } मिटा दिया गया
core-git-the-working-changes-no-longer-match = कार्यशील परिवर्तन अब इस पूर्वावलोकन से मेल नहीं खाते. छोड़ने से पहले उन्हें फिर से देखें.
core-git-restored-discarded-changes = छोड़े गए परिवर्तनों को बहाल किया
core-git-resolve-and-stage-every-conflicted-file = कमिट करने से पहले प्रत्येक संघर्ष वाली फ़ाइल को हल करें और स्टेज करें। Commit All स्वचालित रूप से संघर्षों को हल नहीं कर सकता।
core-git-type-a-commit-summary-first = पहले एक कमिट सारांश टाइप करें
core-git-amend-commit = कमिट संशोधित करें
core-git-undo-commit = कमिट
core-git-amended-previous-commit = पिछले कमिट को संशोधित किया गया
core-git-committed = कमिट किया गया
core-git-the-pull-request-has-an-invalid =  pull अनुरोध में एक अवैध स्रोत कमिट है.
core-git-the-pull-request-changed-during-checkout = चेकआउट के दौरान  pull अनुरोध बदल गया. इसे ताज़ा करें और फिर कोशिश करें.
core-git-checked-out-the-pull-requests-source = पुल अनुरोध के स्रोत कमिट को चेक आउट किया गया

core-git-created-branch-but-could-not-check =
    शाखा { $name } बनाया, लेकिन इसे बाहर नहीं चेक कर सका.

    { $message }

core-git-created-and-checked-out = बनाया और चेकआउट किया गया { $name }
core-git-created-branch = शाखा { $name } बनाया
core-git-the-local-branch-is-protected-or = स्थानीय शाखा सुरक्षित है या अब सम्मिलित कमिट से मेल नहीं खाता है.
core-git-deleted = { $name } हटा दिया गया
core-git-the-remote-branch-is-no-longer = रिमोट शाखा अब कॉन्फ़िगर नहीं है.
core-git-the-remote-branch-name-is-invalid = रिमोट शाखा नाम अवैध है.
core-git-deleted-2 = { $remote_branch } हटा दिया गया
core-git-the-branchs-upstream-changed-refresh-and = शाखा के अपस्ट्रीम बदल गया. ताज़ा करें और फिर कोशिश करें.
core-git-the-branchs-upstream-configuration-has-several = शाखा के अपस्ट्रीम विन्यास में कई प्रविष्टियाँ हैं. दूरस्थ शाखा को मिटाने से पहले इसे ठीक करें.
core-git-the-branchs-upstream-isnt-a-remote =  इस शाखा का अपस्ट्रीम एक दूरस्थ शाखा नहीं है।
core-git-pushes-to-several-or-no-addresses = { $remote } कई या कोई पता नहीं पुश करता है. { $remote_branch } अलग से मिटाएँ.
core-git-could-not-check-s-default-branch = { $remote } की डिफ़ॉल्ट शाखा नहीं जाँच सका, इसलिए कुछ भी मिटा नहीं गया: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } एक डिफ़ॉल्ट शाखा रिपोर्ट नहीं करता है, इसलिए कुछ भी मिटाया नहीं गया. { $remote_branch } को अलग से मिटाएं.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } रिमोट की डिफ़ॉल्ट ब्रांच है। केवल { $name } हटाएं, या होस्टिंग सेवा पर डिफ़ॉल्ट ब्रांच पहले बदलें।
core-git-deleted-locally-could-not-delete = स्थानीय रूप से { $name } हटा दिया गया। { $remote_branch } हटा नहीं सका।: { $message }
core-git-deleted-and =  { $name } और { $remote_branch } मिटाए गए
core-git-renamed-to = { $old } से { $new } के लिए नाम बदल दिया गया
core-git-created-tag = टैग { $name } बनाया गया
core-git-deleted-tag = मिटा दिया टैग { $name }
core-git-choose-a-valid-tag-name = कृपया एक वैध टैग नाम चुनें.
core-git-the-selected-remote-no-longer-exists = चयनित रिमोट अब मौजूद नहीं है.
core-git-local-tag-no-longer-exists = स्थानीय टैग { $name } अब मौजूद नहीं है।

core-git-pushed-tag =
    { $action ->
        [delete] { $remote } से टैग { $name } मिटाया
       *[push] टैग { $name } को { $remote } में धकेल दिया
    }

core-git-fetched-all-remotes = सभी रिमोट प्राप्त किया
core-git-check-out-a-local-branch-before = पुल करने से पहले एक स्थानीय ब्रांच चेक आउट करें।
core-git-set-an-upstream-branch-before-pulling = खींचे जाने से पहले अपस्ट्रीम शाखा सेट करें.
core-git-pulled-fast-forward-only = खींचा गया (फास्ट- फॉरवर्ड के लिए ही)
core-git-pulled-rebase = पुल किया गया (रीबेस)
core-git-pulled = पुल किया गया
core-git-pull-local-branch = पुल (स्थानीय ब्रांच)
core-git-review-the-branch-and-destination-again = एक पुश को बलपूर्वक करने से पहले शाखा और गंतव्य को फिर से देखें.
core-git-the-branch-commit-push-destination-or = पुष्टि के बाद शाखा, कमिट, पुश गंतव्य या दूरस्थ टिप बदल गया. पुश को फिर से देखें.
core-git-pushed-the-reviewed-commit = समीक्षा की गई कमिट को पुश किया
core-git-push-is-not-available-when-in = जब एक अलग HEAD स्थिति में हो तो पुश उपलब्ध नहीं है
core-git-this-repository-has-no-remote-to = इस भंडार में पुश करने के लिए कोई रिमोट नहीं है. पहले एक जोड़ें.
core-git-pushed-2 = { $branch } पुश किया गया
core-git-force-pushed = { $name } को फोर्स पुश किया गया
core-git-local-branch-no-longer-exists = स्थानीय ब्रांच { $branch } अब मौजूद नहीं है।
core-git-choose-a-server-remote-for-this = पुश करने से पहले इस शाखा के लिए एक रिमोट सर्वर चुनें.
core-git-the-branch-upstream-must-point-to = अपस्ट्रीम ब्रांच एक रिमोट ब्रांच को इंगित करनी चाहिए।
core-git-the-branch-no-longer-exists =  यह शाखा अब अस्तित्व में नहीं है।
core-git-the-branchs-upstream-changed-during-the = फ़ेच के दौरान ब्रांच का अपस्ट्रीम बदल गया। पुनः प्रयास करें।
core-git-the-branch-or-its-upstream-no = ब्रांच या उसकी अपस्ट्रीम अब मौजूद नहीं है।
core-git-is-up-to-date-with = { $branch } { $ref_name } के साथ अद्यतन है
core-git-stashed-changes = स्टैश किए गए बदलाव
core-git-finish-or-abort-the-current-git = एक हंक को स्टैश करने से पहले वर्तमान Git ऑपरेशन को समाप्त करें या रद्द करें।
core-git-stashed-the-selected-changes = चयनित परिवर्तनों को स्टैश किया गया
core-git-popped-stash = स्टैश पॉप करें
core-git-applied-stash = स्टैश लागू करें
core-git-created-from-stash = स्टैश से { $name } बनाया गया
core-git-resolve-the-unmerged-files-before-deleting = स्टैश हटाने से पहले अनमर्ज की गई फ़ाइलों को हल करें।
core-git-deleted-stash = स्टैश हटा दिया गया
core-git-choose-a-soft-mixed-or-hard = सॉफ्ट, मिक्स्ड या हार्ड रीसेट चुनें.
core-git-reset-branch = शाखा रीसेट करें
core-git-rebase-onto = { $ref_name } पर रीबेस करें
core-git-rebased-onto = { $ref_name } पर पुनर्आधारित
core-git-the-git-operation-changed-review-the = Git ऑपरेशन बदल गया है। रद्द करने से पहले वर्तमान स्थिति की समीक्षा करें।
core-git-merge-aborted = मर्ज रद्द
core-git-unsupported-recovery-command = असमर्थित पुनर्प्राप्ति कमांड.
core-git-git-operation-updated = Git ऑपरेशन अपडेट किया गया
core-git-rebase-aborted = रीबेस रद्द
core-git-rebase-paused-amend-or-split-the = रिबेस ठहरा. कमिट को संशोधित या विभाजित करें, फिर चुनें जारी रखें रिबेस.
core-git-undo-rebase = रीबेस
core-git-rebase-continued = रीबेस जारी
core-git-skipped-commit = छोड़ा गया कमिट
core-git-remote-refs-changed = रिमोट रेफ़्स बदले गए
core-git-reset-the-current-bisect-before-starting = एक नया प्रारंभ करने से पहले वर्तमान द्विभाजन रीसेट करें.
core-git-no-bisect-is-in-progress = कोई बिसेक्ट प्रगति पर नहीं है।
core-git-finish-the-current-git-operation-and = ट्रैक किए गए परिवर्तनों को पहले वर्तमान Git ऑपरेशन को समाप्त करें और कमिट करें या स्टैश करें।
core-git-choose-a-commit-for-this-bisect = इस द्विभाजन चरण के लिए एक कमिट चुनें.
core-git-git-could-not-resolve-the-selected = Git चयनित कमिट को हल नहीं कर सका।
core-git-choose-a-known-good-ancestor-of = खराब कमिट के लिए एक ज्ञात- अच्छा पूर्वज चुनें.
core-git-the-first-bad-commit-is-known = पहला खराब कमिट ज्ञात है. समाप्त करने के लिए इस द्विभाजन को रीसेट करें.
core-git-unknown-bisect-action = अज्ञात बिसेक्ट कार्रवाई।
core-git-bisect-reset = बिसेक्ट रीसेट
core-git-bisect-updated = बिसेक्ट अपडेट किया गया
core-git-repository-maintenance-completed = भंडार मेंटेनेंस पूरा
core-git-commit-graph-updated = कमिट ग्राफ अद्यतन
core-git-choose-a-supported-maintenance-task = समर्थित रखरखाव कार्य चुनें.
core-git-choose-an-existing-remote = मौजूदा रिमोट चुनें.
core-git-this-fetch-option-is-no-longer = यह फ़ेच विकल्प अब चयनित रिमोट के लिए उपलब्ध नहीं है।
core-git-fetched-repository-history = रिपॉज़िटरी इतिहास फ़ेच किया गया
core-git-fetched = { $remote }: { $changes } लाया गया

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } शाखा अद्यतन
               *[other] { $count } शाखाएँ अद्यतन
            }
        [added]
            { $count ->
                [one] { $count } शाखा जोड़ा गया
               *[other] { $count } शाखाएँ जोड़ी गईं
            }
       *[deleted]
            { $count ->
                [one] { $count } शाखा मिटाई गई
               *[other] { $count } शाखाएँ मिटा दी गईं
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote } फ़ेच किया गया: रिमोट ब्रांचेस पहले से ही अद्यतन हैं
core-git-fetched-2 = { $remote } फ़ेच किया गया
core-git-remote-updated = रिमोट अपडेट हुआ
core-git-removed-remote = रिमोट { $name } हटाया
core-git-worktree-created-at = { $path } पर वर्कट्री बनाया गया
core-git-worktree-locked = वर्कट्री लॉक
core-git-worktree-unlocked = वर्कट्री अनलॉक
core-git-submodule-added = सब- मॉड्यूल जोड़ा गया
core-git-submodules-updated = सबमॉड्यूल अपडेट किए गए
core-git-updated-the-submodule-url = सबमॉड्यूल URL अपडेट किया गया
core-git-the-submodule-has-local-work-commit = सबमॉड्यूल में लोकल वर्क है। हटाने से पहले उसे कमिट करें, स्टैश करें, या बैकअप लें।
core-git-the-submodule-folder-contains-local-files = सब- मॉड्यूल फ़ोल्डर में स्थानीय फ़ाइलें हैं. इसे हटाने से पहले उन्हें बैकअप करें.
core-git-removed-submodule = हटाया सब- मॉड्यूल { $path }
core-git-its-upstream-changed = { $branch } (इसका अपस्ट्रीम बदला गया)

core-git-deleted-branches =
    { $count ->
        [one] { $count } ब्रांच डिलीट की गई
       *[other] { $count } ब्रांच डिलीट की गईं
    }

core-git-could-not-delete-2 = मिटा नहीं सका: { $failed }
core-git-opening-in-the-diff-tool = डिफ़ औज़ार में { $file } खोल रहा है
core-git-opening-in-the-merge-tool = मर्ज टूल में { $file } खोल रहे हैं
core-git-the-branch-changed-while-recompose-was = शाखा बदली जब Recompose खुला था. परिवर्तनों को फिर से देखें.
core-git-the-staged-files-changed-while-recompose = Recompose खुले होने पर स्टेज की गई फ़ाइलें बदली गईं। परिवर्तनों की फिर से समीक्षा करें।
core-git-the-proposed-commits-no-longer-cover = प्रस्तावित कमिट्स उन फ़ाइलों को कवर नहीं करते हैं जिन्हें पुनर्गठित करने की आवश्यकता है।
core-git-partially-composed-commits = आंशिक रूप से बनाया गया कमिट
core-git-commit-of-completed-commits-remain-and = { $total } में से { $number } कमिट: { $message }। पूर्ण कमिट्स बने रहते हैं और उन्हें अनडू किया जा सकता है।
core-git-the-recomposed-tree-differs-from-the = पुनर्संयोजित ट्री मूल से भिन्न है

core-git-composed-commits =
    { $count ->
        [one] { $count } कम्पोजिट कमिट
       *[other] { $count } कम्पोजिट कमिट
    }

core-git-created-commits =
    { $count ->
        [one] बनाया गया { $count } कमिट
       *[other] बनाया { $count } कमिट
    }

core-git-stash-the-selected-rename-by-itself = चयनित रीनेम को खुद ही स्टैश करें।
core-git-discard-the-selected-rename-by-itself = चयनित रीनेम को स्वयं ही छोड़ दें।
core-git-stashed-rename-to = रीनेम को { $destination } में स्टैश किया गया
core-git-stashed-1-file = 1 फ़ाइल स्टैश की गई
core-git-cannot-stash-changes-one-of-the = परिवर्तन स्टैश नहीं किए जा सकते - स्टैश करने के लिए फ़ाइलों में से कोई भी परिवर्तन नहीं है।

core-git-stashed-files =
    { $count ->
        [one] { $count } फ़ाइल स्टैश की गई
       *[other] { $count } फ़ाइलें स्टैश की गईं
    }

core-git-commit-or-unstage-your-staged-changes = स्टैश की गई फ़ाइल लागू करने से पहले अपनी स्टेज की गई परिवर्तनों को कमिट करें या अनस्टेज करें।
core-git-stash-or-commit-the-current-changes = स्टैश किए गए संस्करण को लागू करने से पहले { $path } में वर्तमान परिवर्तनों को स्टैश करें या कमिट करें।
core-git-took-from-the-stash = स्टैश से { $path } लिया
core-git-that-change-could-not-be-found = यह परिवर्तन कमिट में नहीं पाया जा सका.
core-git-could-not-revert-the-hunk-has = हंक को वापस नहीं कर सका: { $error } ({ $file } को उस कमिट के बाद से बदल दिया गया है)
core-git-revert-hunk-in = { $file } में हंक को रीवर्ट करें
core-git-reverted-the-change-in-it-is = { $file } में परिवर्तन को वापस किया गया; यह अब एक अनकमिट परिवर्तन है
core-git-the-hunk-could-not-be-reverted = हंक को वापस नहीं किया जा सका क्योंकि { $file } तब से बदल गया है: { $error }
core-git-patch-applied = पैच लागू किया गया
core-git-git-lfs-enabled-for-this-repository = इस रिपॉज़िटरी के लिए Git LFS सक्षम है
core-git-lfs-now-tracks = LFS अब { $pattern } को ट्रैक करता है
core-git-lfs-no-longer-tracks = LFS अब { $pattern } को ट्रैक नहीं करता
core-git-lfs-files-downloaded = LFS फ़ाइलें डाउनलोड की गईं
core-git-download-lfs-object = LFS वस्तु डाउनलोड करें
core-git-lfs-object-downloaded-to-the-local = स्थानीय कैश में LFS वस्तु डाउनलोड किया गया
core-git-restore-lfs-file = LFS फ़ाइल बहाल करें
core-git-restored-the-lfs-working-file = LFS कार्यशील फ़ाइल बहाल किया
core-git-cache-cleanup-requires-a-remote-that = कैश क्लीनअप के लिए एक रिमोट की आवश्यकता है जो Git LFS बैच सत्यापन का समर्थन करता हो।
core-git-the-lfs-cache-changed-preview-cleanup = LFS कैश बदल गया है। ऑब्जेक्ट हटाने से पहले सफ़ाई का पूर्वावलोकन फिर से देखें।
core-git-git-lfs-cache-cleaned-up = Git LFS कैश साफ किया गया
core-git-locked = तालाबंद { $path }
core-git-unlocked = { $path } अनलॉक किया गया
core-git-added-to-gitignore = .gitignore में { $pattern } जोड़ा गया
core-git-sparse-checkout-updated = स्पार्स चेकआउट अपडेट हुआ
core-git-sparse-checkout-turned-off = स्पार्स चेकआउट बंद किया गया
core-git-gitflow-has-been-initialized = Gitflow आरंभ किया गया है

core-git-started =
    { $kind ->
        [feature] प्रारंभ फ़ीचर '{ $name }'
        [release] जारी '{ $name }' प्रारंभ किया
       *[hotfix] हॉटफ़िक्स '{ $name }' प्रारंभ किया
    }

core-git-a-branch-or-tag-changed-after = समीक्षा के बाद एक ब्रांच या टैग बदल गया है। Gitflow फ़िनिश पूर्वावलोकन को फिर से खोलें।

core-git-finished =
    { $kind ->
        [feature] सुविधा '{ $name }' समाप्त
        [release] रिलीज़ '{ $name }' समाप्त
       *[hotfix] हॉटफिक्स '{ $name }' समाप्त
    }

core-git-choose-a-commit-on-the-checked = ठीक किए गए ब्रांच पर एक कमिट चुनें।
core-git-finish-the-current-git-operation-before = फ़िक्सअप कमिट बनाने से पहले वर्तमान Git ऑपरेशन समाप्त करें।
core-git-fixup-commit = फिक्सअप कमिट
core-git-created-fixup-commit-from-staged-changes = स्टेज की गई परिवर्तनों से फिक्सअप कमिट बनाया गया।
core-git-the-branch-tip-or-base-changed = इस योजना तैयार होने के बाद ब्रांच, टिप या बेस बदल गया है। प्लानर को फिर से खोलें और वर्तमान इतिहास की समीक्षा करें।
core-git-interactive-rebase = इंटरैक्टिव रीबेस
core-git-rebase-complete = रीबेस पूर्ण
core-git-the-rebase-paused-check-conflicts-or = रिबेस ठहरा. द्वंद्व या Git गतिविधि लॉग जाँचें, फिर जारी रखें, छोड़ें या रिबेस को रद्द करें.
core-git-the-cherry-pick-target-changed-review = चेरी-पिक लक्ष्य बदल गया है। चयनित कमिट की फिर से समीक्षा करें।
core-git-interactive-cherry-pick = इंटरैक्टिव चेरी पिक
core-git-cherry-pick-complete = चेरी पिक पूरा हुआ
core-git-choose-the-files-to-restore = बहाल करने के लिए फ़ाइल चुनें.
core-git-none-of-these-files-exist-in = इनमें से कोई भी फ़ाइल उस कमिट में मौजूद नहीं है.
core-git-the-changes-were-kept-in-stashes = परिवर्तन स्टैश में रखे गए थे। पुनर्स्थापना बैकअप सहेजा नहीं जा सका।: { $message }

core-git-restored-files-from =
    { $count ->
        [one] { $commit } से { $count } फ़ाइल बहाल किया
       *[other] { $commit } से { $count } फ़ाइलों को बहाल किया
    }

core-git-choose-current-or-incoming-conflict-contents = वर्तमान या आने वाली कॉन्फ्लिक्ट सामग्री चुनें।
core-git-is-no-longer-an-unresolved-file = { $path } अब एक अपरिभाषित फ़ाइल नहीं है. इसके परिवर्तनों को पहले ताज़ा करें.
core-git-could-not-back-up = { $path } का बैकअप नहीं लिया जा सका: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    { $path }: { $error } बहाल नहीं कर सका. मूल विषयवस्तु { $recovery } पर रखा गया है

core-git-took-current = वर्तमान लिया
core-git-took-incoming = आने वाला लिया
core-git-marked-resolved = हल किया गया चिह्नित
core-git-marked-conflicted = कॉन्फ्लिक्ट मार्क किया गया
core-git-conflict-content-cannot-be-decoded = कॉन्फ्लिक्ट सामग्री में अपठनीय बाइट्स हैं। इसके रिपॉज़िटरी एन्कोडिंग को चुनें या समीक्षा किए गए आउटपुट को स्पष्ट रूप से UTF-8 में परिवर्तित करें।
core-git-saved-and-resolved = सहेजा और हल किया { $file }
core-git-the-branch-or-target-no-longer = शाखा या लक्ष्य अब मौजूद नहीं है. भंडार ताज़ा करें और फिर कोशिश करें.
core-git-fast-forwarded-to-2 = { $ref_name } को { $target } तक फास्ट-फॉरवर्ड किया गया
core-git-open-the-worktree-that-has-checked = फास्ट-फॉरवर्ड करने से पहले उस वर्कट्री को खोलें जिसमें { $ref_name } चेक आउट है।
core-git-cannot-be-fast-forwarded-to = { $ref_name } को { $target } तक फास्ट-फॉरवर्ड नहीं किया जा सकता है।
core-git-upstream-removed = अपस्ट्रीम हटाया गया
core-git-now-tracks = { $branch } अब { $upstream } ट्रैक
core-git-stash-message-updated = स्टैश संदेश अपडेट किया गया
core-git-remote-added = रिमोट जोड़ा गया

core-git-undo-discard =
    { $what ->
        [lines] { $file } में पंक्तियों को नष्ट करें
       *[hunk] { $file } में टुकड़ा फेंक दें
    }

core-git-select-commits-to-cherry-pick = चेरी-पिक के लिए कमिट चुनें।
core-git-this-selection-includes-a-merge-commit = इस चयन में एक मर्ज कमिट शामिल है। इसके मुख्य लाइन पैरेंट को चुनने के लिए इसे व्यक्तिगत रूप से चेरी-पिक करें।

core-git-cherry-picked-commits =
    { $count ->
        [one] चेरी ने { $count } कमिट चुना
       *[other] चेरी ने { $count } कमिट चुने
    }

core-git-auto-fetch-timed-out-fetch-manually = ऑटो-फ़ेच टाइम आउट हो गया। पुनः प्रयास के लिए मैन्युअल रूप से फ़ेच करें।
core-git-auto-fetch-failed-fetch-manually-for = ऑटो-फ़ेच विफल रहा। अधिक जानकारी के लिए मैन्युअल रूप से फ़ेच करें।
core-git-removed-stale-worktree-registration = पुराना वर्कट्री पंजीकरण हटाया.
core-git-this-worktree-is-no-longer-stale = यह वर्कट्री अब पुराना नहीं है या इसका Git लिंक बदल गया है। हटाने को फिर से ताज़ा करें और समीक्षा करें।
core-git-worktree-removed = वर्कट्री हटा दिया गया।
core-git-this-worktree-or-its-branch-changed = इस वर्कट्री या इसकी ब्रांच बदल गई है। हटाने को फिर से ताज़ा करें और समीक्षा करें।
core-git-the-branchs-upstream-changed-refresh-and-2 = शाखा के अपस्ट्रीम बदल गया. ताज़ा करें और हटाने को फिर से देखें.
core-git-could-not-delete-3 = { $message } मिटा नहीं सका { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } स्थानीय रूप से मिटा दिया गया. दूरस्थ शाखा को मिटा नहीं सका: { $detail }
core-git-deleted-4 = { $message } ने { $branch } हटा दी।
core-git-unresolved-changes-still-need-attention-in = { $operation }. कार्यशील परिवर्तनों में अभी भी हल न होने वाले परिवर्तनों पर ध्यान देने की जरूरत है।
core-git-working-tree-is-clean = { $operation }। वर्किंग ट्री साफ़ है।
core-git-review-working-changes-staged-and-unstaged = { $operation }. वर्किंग चेंजेस की समीक्षा करें। { $staged_count } स्टेज की गई और { $unstaged_count } स्टेज नहीं की गई प्रविष्टियाँ बची हैं।
core-git-refresh-working-changes-to-verify-what = { $operation }. कार्यशील परिवर्तनों को ताज़ा करें जो शेष है उसे सत्यापित करने के लिए.
core-git-stash-git-saved-the-local-tracked = स्टैश · Git ने स्थानीय ट्रैक किए गए परिवर्तनों को अस्थायी रूप से सहेज लिया।
core-git-pull-integration-stopped-on-conflicts = पुल · कॉन्फ्लिक्ट्स पर इंटीग्रेशन रुका हुआ।
core-git-pull-the-command-stopped-see-the = पुल · कमांड रुक गया। नीचे Git आउटपुट देखें।
core-git-pull-the-branch-tip-stayed-the = पुल · ब्रांच टिप वही रही।
core-git-pull-updated-the-checked-out-branch = पुल · चेक-आउट ब्रांच को अद्यतन किया गया।
core-git-reapply-git-hit-conflicts-and-kept = पुनः लागू करें · Git में टकराव हुए और स्टैशेस में एक प्रति रखी गई।
core-git-reapply-git-hit-conflicts-look-in = पुनः लागू करें · Git में टकराव हुए। रखी गई प्रति के लिए स्टैशेस में देखें।
core-git-reapply-git-restored-the-local-changes = पुनः लागू करें · Git ने स्थानीय परिवर्तनों को पुनर्स्थापित किया।
core-git-reapply-git-did-not-report-a = पुनः लागू करें · Git ने पूर्ण पुनर्स्थापना की रिपोर्ट नहीं की।
core-git-pull = पुल· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = इस स्टैश्ड रीनेम को पुनर्स्थापित करने से पहले अपने स्टेज किए गए परिवर्तनों को कमिट करें या स्टेज से हटाएँ।
core-git-resolve-the-existing-conflicts-before-restoring = किसी अन्य स्टैश को पुनर्स्थापित करने से पहले मौजूदा टकरावों को हल करें।
core-git-the-stash-list-changed-select-the = स्टैश सूची बदल गई है। इसे पुनर्स्थापित करने से पहले स्टैश को फिर से चुनें।
core-git-git-could-not-restore-the-original = { $success }। Git मूल स्टेजिंग स्थिति को पुनर्स्थापित नहीं कर सका।
core-git-cannot-discard-changes-while-is-in = "{ $path }" उपयोग में होने पर परिवर्तनों को हटाना संभव नहीं है। इसे उपयोग करके प्रोग्राम बंद करें, फिर से प्रयास करें।

core-git-git-saved-a-backup-in-stashes =
    Git ने साफ करने में विफल होने से पहले Stashes में बैकअप सहेजा. कुछ परिवर्तन पहले ही हटा दिए जा चुके हो सकते हैं.
    { $message }

core-git-discarded-changes-a-backup-is-available = त्यागे गए परिवर्तन. एक बैकअप क्रियाएँ के अंतर्गत उपलब्ध है.
core-git-discarded-changes-the-backup-was-kept = हटाए गए बदलाव। बैकअप स्टैश में रखा गया था।
core-git-return-to-the-original-branch-and = रिपॉज़िटरी बदल गई है। इस कार्रवाई को पूर्ववत करने या दोहराने से पहले मूल शाखा और मूल कमिट पर लौटें।
core-git-this-branch-or-its-settings-changed = अनडू के बाद इस ब्रांच या इसकी सेटिंग्स बदल गई; इसे हटाने से मना किया गया।
core-git-the-deleted-branch-or-its-settings = मिटाई शाखा या इसके विन्यास बाहरी रूप से फिर से बनाया गया. उन्हें मिटाकर लिखने से इनकार कर रहा है.
core-git-the-renamed-branch-moved-or-no = शाखा का नाम बदल दिया गया है या अब मौजूद नहीं है.
core-git-this-branch-has-changed-since-the = रिकॉर्ड किए गए क्रिया के बाद से यह शाखा बदल गई है; अपने नए कमिट को मिटाने से इनकार कर रहा है.
core-git-return-to-the-created-branch-before = निर्माण को अनडू करने से पहले बनाई गई ब्रांच पर लौटें।
core-git-return-to-the-original-checkout-before = शाखा सृजन को फिर से करने से पहले मूल चेकआउट में वापस जाएँ.
core-git-return-to-the-branch-and-commit = अनडू या रीडू करने से पहले उस ब्रांच और कमिट पर लौटें जहाँ यह रीसेट किया गया था।
core-git-stash-or-commit-your-changes-before = हार्ड रीसेट को अनडू या रीडू करने से पहले अपने बदलावों को स्टैश करें या कमिट करें।
core-git-the-working-tree-changed-after-undo = पूर्ववत करने के बाद कार्यशील ट्री बदल गया. इस क्रिया को दोहराने के बजाए वांछित फ़ाइलों को फिर से छोड़ें.
core-git-check-out-another-branch-before-undoing = इस फास्ट-फॉरवर्ड को अनडू या रीडू करने से पहले किसी अन्य ब्रांच को चेक आउट करें।
core-git-the-branch-moved-after-this-fast = इस फास्ट-फॉरवर्ड के बाद ब्रांच बदल गई; इसे अनडू या रीडू करने से मना किया गया है।
core-git-the-checkout-stash-is-no-longer = चेकआउट स्टैश अब स्टैश में नहीं है।
core-git-could-not-find-the-checkout-stash = चेकआउट स्टैश नहीं मिला: { $error }
core-git-the-working-tree-has-changes-or = वर्किंग ट्री में बदलाव हैं या जांच नहीं की जा सकी। स्टैश रखा गया था।
core-git-could-not-restore-the-checkout-stash = चेकआउट स्टैश को पुनर्स्थापित नहीं किया जा सका। इसे रखा गया था। { $message }
core-git-restored-the-stashed-changes = स्टैश किए गए परिवर्तनों को पुनर्स्थापित किया गया।
core-git-restored-the-stashed-changes-review-stashes = स्टैश किए गए बदलावों को पुनर्स्थापित किया गया। सहेजी गई प्रति के लिए स्टैश की समीक्षा करें।
core-git-nothing-to-undo = पूर्ववत करने के लिए कुछ नहीं
core-git-undo-successful = सफलतापूर्वक पूर्ववत करें: { $label }
core-git-undo-failed = अनडू विफल: { $message }
core-git-nothing-to-redo = पुनः करने के लिए कुछ नहीं है
core-git-redo-successful = पुनः प्रयास सफल: { $label }
core-git-redo-failed = फिर से करना असफल: { $message }
core-git-cannot-safely-verify-a-non-utf = फिर से करने के लिए गैर-UTF-8 फ़ाइल नाम को सुरक्षित रूप से सत्यापित नहीं कर सकता है.
core-git-saved-tag-target-invalid = सहेजा गया टैग लक्ष्य अवैध है. टैग को बदला नहीं गया.
core-git-persistent-undo-unavailable = { $path } पर स्थायी अनडू लोड नहीं किया जा सका: { $error }। मौजूदा फ़ाइलें संरक्षित हैं। इतिहास सहेजने से पहले GitCraft को पुनः आरंभ करने और स्टोरेज ठीक करने के लिए ठीक करें।
core-git-show-whitespace-changes-to-change-parts = इस डिफ़ या स्टेज, हटाएँ, स्टैश या इस डिफ़ के हिस्से को रीवर्ट करने के लिए सभी व्हाइटस्पेस बदलाव दिखाएँ।
core-git-select-paths-first = कम से कम एक फ़ाइल चुनें.
core-git-resolution-saved-not-staged = { $file } को वर्किंग ट्री में सहेजा गया, लेकिन GitCraft समाधान को स्टेज नहीं कर सका। वर्किंग फ़ाइल और इंडेक्स की समीक्षा करें। { $message }
core-git-keep-one-commit = पूरी ब्रांच का इतिहास दोबारा लिखते समय कम से कम एक कमिट रखें।
core-git-empty-pick = इस चेरी-पिक में कमिट करने के लिए कोई बदलाव नहीं बचा है। आगे बढ़ने के लिए कमिट छोड़ें चुनें।
core-git-revert-side = { $subject } को वापस लेना
core-git-pick-paused = चेरी-पिक रुका हुआ है। टकराव सुलझाकर आगे बढ़ें या यह कमिट छोड़ दें।
core-git-stash-path-collision = इस स्टैश को बहाल करने से पहले { $file } को कहीं और ले जाएँ या इसका नाम बदलें। स्टैश की अनट्रैक की गई फ़ाइल एक मौजूदा पथ को अधिलेखित कर देगी।
core-git-discard-needs-history = बदलाव हटाने से पहले फ़ाइलों का बैकअप लेने के लिए GitCraft को शुरुआती कमिट चाहिए। पहले एक कमिट बनाएँ।
core-git-push-reset-upstreams = इस ब्रांच की कई अपस्ट्रीम ब्रांच हैं। मौजूदा अपस्ट्रीम सेटिंग हटाएँ, एक अपस्ट्रीम तय करें और दोबारा पुश करें।
core-git-pull-upstream-gone = अपस्ट्रीम ब्रांच { $upstream } नहीं मिली। रिमोट ब्रांच को अपडेट करने के लिए फ़ेच करें या दूसरी ब्रांच चुनने के लिए अपस्ट्रीम सेट करें का उपयोग करें।
